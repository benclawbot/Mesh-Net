//! Local synthetic-only prototype. One OS account is the trust boundary; no remote API.
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod worker;
use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305, XNonce,
    aead::{Aead, Payload},
};
use fs2::FileExt;
use mesh_core::{FIXTURE_ROWS, FIXTURE_SHA, sha, validate_fixture};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde_json::{Value, json};
use std::{
    fs::{self, DirBuilder, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    time::Duration,
};
pub use worker::worker;
type E = Box<dyn std::error::Error>;
type R<T> = Result<T, E>;
const MAX_OBJECT: usize = FIXTURE_ROWS as usize * 8 + 24 + 16;
fn boot() -> R<String> {
    Ok(fs::read_to_string("/proc/sys/kernel/random/boot_id")?
        .trim()
        .into())
}
fn now() -> R<i64> {
    let mut t = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    if unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) } != 0 {
        return Err("NO_SUSPEND_SAFE_CLOCK".into());
    }
    Ok(t.tv_sec * 1000 + t.tv_nsec / 1_000_000)
}
fn good_id(id: &str) -> R<()> {
    if id.is_empty()
        || id.len() > 64
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
    {
        return Err("INVALID_JOB_ID".into());
    }
    Ok(())
}
fn private_dir(p: &Path) -> R<()> {
    let m = fs::symlink_metadata(p)?;
    if !m.is_dir() || m.mode() & 0o077 != 0 || m.uid() != unsafe { libc::geteuid() } {
        return Err("PRIVATE_OWNER_DIRECTORY_REQUIRED".into());
    }
    Ok(())
}
fn file(p: &Path) -> R<File> {
    Ok(OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(p)?)
}
fn bytes(p: &Path, max: usize) -> R<Vec<u8>> {
    let mut v = Vec::new();
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(p)?
        .take(max as u64 + 1)
        .read_to_end(&mut v)?;
    if v.len() > max {
        return Err("OBJECT_SIZE_LIMIT".into());
    }
    Ok(v)
}
fn random<const N: usize>() -> R<[u8; N]> {
    let mut v = [0; N];
    File::open("/dev/urandom")?.read_exact(&mut v)?;
    Ok(v)
}
fn connect(path: &Path, create: bool) -> R<Connection> {
    if rusqlite::version_number() < 3051003 {
        return Err("SQLITE_WAL_FIX_REQUIRED".into());
    }
    let mut flags = OpenFlags::SQLITE_OPEN_READ_WRITE
        | OpenFlags::SQLITE_OPEN_NO_MUTEX
        | OpenFlags::SQLITE_OPEN_NOFOLLOW;
    if create {
        flags |= OpenFlags::SQLITE_OPEN_CREATE
    }
    let c = Connection::open_with_flags(path, flags)?;
    c.busy_timeout(Duration::from_millis(3000))?;
    if create {
        let _: String = c.query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))?;
    }
    c.execute_batch("PRAGMA synchronous=FULL; PRAGMA foreign_keys=ON; PRAGMA trusted_schema=OFF;")?;
    let mode: String = c.query_row("PRAGMA journal_mode", [], |r| r.get(0))?;
    let sy: i32 = c.query_row("PRAGMA synchronous", [], |r| r.get(0))?;
    let fk: i32 = c.query_row("PRAGMA foreign_keys", [], |r| r.get(0))?;
    if mode != "wal" || sy != 2 || fk != 1 {
        return Err("UNSAFE_JOURNAL_MODE".into());
    }
    Ok(c)
}
fn cipher(p: &Path) -> R<XChaCha20Poly1305> {
    let k = p.join("owner.key");
    let m = fs::symlink_metadata(&k)?;
    if !m.is_file() || m.uid() != unsafe { libc::geteuid() } || m.mode() & 0o077 != 0 {
        return Err("OWNER_KEY_PERMISSIONS".into());
    }
    let b = bytes(&k, 32)?;
    XChaCha20Poly1305::new_from_slice(&b).map_err(|_| "OWNER_KEY_UNAVAILABLE".into())
}
fn aad(id: &str) -> Vec<u8> {
    format!("mesh-net:local-fixture:v1:{id}").into_bytes()
}
fn object(p: &Path, id: &str) -> PathBuf {
    p.join("objects").join(format!("{id}.enc"))
}
fn seal(p: &Path, id: &str, raw: &[u8]) -> R<String> {
    private_dir(&p.join("objects"))?;
    let nonce = random::<24>()?;
    let c = cipher(p)?
        .encrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: raw,
                aad: &aad(id),
            },
        )
        .map_err(|_| "SEAL_FAILED")?;
    let mut record = nonce.to_vec();
    record.extend(c);
    let mut f = file(&object(p, id))?;
    f.write_all(&record)?;
    f.sync_all()?;
    File::open(p.join("objects"))?.sync_all()?;
    Ok(sha(&record))
}
fn unseal(p: &Path, id: &str, digest: &str) -> R<Vec<u8>> {
    private_dir(&p.join("objects"))?;
    let b = bytes(&object(p, id), MAX_OBJECT)?;
    if b.len() != MAX_OBJECT || sha(&b) != digest {
        return Err("RETAINED_OBJECT_MISSING_OR_CHANGED".into());
    }
    let plain = cipher(p)?
        .decrypt(
            XNonce::from_slice(&b[..24]),
            Payload {
                msg: &b[24..],
                aad: &aad(id),
            },
        )
        .map_err(|_| "OWNER_READ_FAILED")?;
    Ok(plain)
}
pub fn init(p: &Path) -> R<Value> {
    DirBuilder::new().mode(0o700).create(p)?;
    private_dir(p)?;
    DirBuilder::new().mode(0o700).create(p.join("objects"))?;
    let mut k = file(&p.join("owner.key"))?;
    k.write_all(&random::<32>()?)?;
    k.sync_all()?;
    file(&p.join("worker.lock"))?.sync_all()?;
    let a = connect(&p.join("authority.sqlite"), true)?;
    a.execute_batch("
 CREATE TABLE control(singleton INTEGER PRIMARY KEY CHECK(singleton=1),paused INTEGER NOT NULL CHECK(paused IN(0,1))); INSERT INTO control VALUES(1,0);
 CREATE TABLE jobs(id TEXT PRIMARY KEY,phase TEXT NOT NULL CHECK(phase IN('GRANTED','STAGED','PUBLISHED','CANCELLED','FAILED','UNKNOWN')),boot TEXT NOT NULL,compute_until INTEGER NOT NULL,verify_until INTEGER,object_digest TEXT,root TEXT,reason TEXT NOT NULL DEFAULT '');
 CREATE TABLE events(seq INTEGER PRIMARY KEY,job TEXT NOT NULL REFERENCES jobs(id),phase TEXT NOT NULL);
 CREATE TRIGGER created AFTER INSERT ON jobs BEGIN INSERT INTO events(job,phase) VALUES(NEW.id,NEW.phase); END;
 CREATE TRIGGER advanced AFTER UPDATE OF phase ON jobs WHEN OLD.phase<>NEW.phase BEGIN INSERT INTO events(job,phase) VALUES(NEW.id,NEW.phase); END;
 CREATE TRIGGER terminal BEFORE UPDATE ON jobs WHEN OLD.phase IN('PUBLISHED','FAILED','CANCELLED','UNKNOWN') BEGIN SELECT RAISE(ABORT,'terminal'); END;")?;
    let w = connect(&p.join("worker.sqlite"), true)?;
    w.execute_batch("CREATE TABLE claims(job TEXT PRIMARY KEY,boot TEXT NOT NULL,released INTEGER NOT NULL CHECK(released IN(0,1)));")?;
    file(&p.join("initialized.v1"))?.sync_all()?;
    File::open(p)?.sync_all()?;
    Ok(
        json!({"initialized":true,"sharing":"off","listening":false,"workload":"synthetic-integer-v1","sqlite":rusqlite::version()}),
    )
}
fn auth(p: &Path) -> R<Connection> {
    private_dir(p)?;
    if !p.join("initialized.v1").is_file() {
        return Err("INCOMPLETE_INITIALIZATION".into());
    }
    connect(&p.join("authority.sqlite"), false)
}
fn paused(a: &Connection) -> R<bool> {
    Ok(
        a.query_row("SELECT paused FROM control WHERE singleton=1", [], |r| {
            r.get(0)
        })?,
    )
}
#[cfg(feature = "fault-injection")]
fn cut(s: &str) {
    if std::env::var("MESH_TEST_CUT").ok().as_deref() == Some(s) {
        std::process::exit(77)
    }
}
#[cfg(not(feature = "fault-injection"))]
fn cut(_: &str) {}
fn live(a: &Connection, id: &str, b: &str) -> R<bool> {
    Ok(a.query_row("SELECT EXISTS(SELECT 1 FROM jobs,control WHERE id=?1 AND phase='GRANTED' AND boot=?2 AND compute_until>?3 AND paused=0)",params![id,b,now()?],|r|r.get(0))?)
}
pub fn status(p: &Path, id: &str) -> R<Value> {
    good_id(id)?;
    let a = auth(p)?;
    let (phase, root, why): (String, Option<String>, String) = a.query_row(
        "SELECT phase,root,reason FROM jobs WHERE id=?1",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    let w = connect(&p.join("worker.sqlite"), false)?;
    let released: Option<bool> = w
        .query_row("SELECT released FROM claims WHERE job=?1", [id], |r| {
            r.get(0)
        })
        .optional()?;
    let mut q = a.prepare("SELECT seq,phase FROM events WHERE job=?1 ORDER BY seq")?;
    let ev = q
        .query_map([id], |r| {
            Ok(json!({"seq":r.get::<_,i64>(0)?,"phase":r.get::<_,String>(1)?}))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let health = if phase == "PUBLISHED" {
        if read_result(p, id).is_ok() {
            "readable-now"
        } else {
            "unreadable-now"
        }
    } else {
        "not-published"
    };
    Ok(
        json!({"job":id,"phase":phase,"root":root,"reason":why,"reader_health":health,"worker_release_recorded":released,"events":ev}),
    )
}
pub fn read_result(p: &Path, id: &str) -> R<Vec<u8>> {
    good_id(id)?;
    let a = auth(p)?;
    let (dig, root): (String, String) = a.query_row(
        "SELECT object_digest,root FROM jobs WHERE id=?1 AND phase='PUBLISHED'",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let raw = unseal(p, id, &dig)?;
    validate_fixture(&raw)?;
    if sha(&raw) != root {
        return Err("ROOT_MISMATCH".into());
    }
    Ok(raw)
}
fn finish(a: &mut Connection, p: &Path, id: &str, b: &str) -> R<()> {
    let dig: String = a.query_row(
        "SELECT object_digest FROM jobs WHERE id=?1 AND phase='STAGED'",
        [id],
        |r| r.get(0),
    )?;
    let raw = unseal(p, id, &dig)?;
    validate_fixture(&raw)?;
    let root = sha(&raw);
    if root != FIXTURE_SHA {
        return Err("ORACLE_MISMATCH".into());
    }
    let tx = a.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let n=tx.execute("UPDATE jobs SET phase='PUBLISHED',root=?1 WHERE id=?2 AND phase='STAGED' AND boot=?3 AND verify_until>?4 AND object_digest=?5 AND (SELECT paused FROM control)=0",params![root,id,b,now()?,dig])?;
    if n != 1 {
        return Err("PUBLICATION_FENCED".into());
    }
    tx.commit()?;
    cut("published");
    Ok(())
}
pub fn run(p: &Path, id: &str) -> R<Value> {
    good_id(id)?;
    let mut a = auth(p)?;
    let guard = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(p.join("worker.lock"))?;
    FileExt::try_lock_exclusive(&guard).map_err(|_| "LOCAL_SLOT_BUSY")?;
    let b = boot()?;
    let old: Option<String> = a
        .query_row("SELECT phase FROM jobs WHERE id=?1", [id], |r| r.get(0))
        .optional()?;
    if let Some(phase) = old {
        match phase.as_str() {
            "GRANTED" => {
                a.execute("UPDATE jobs SET phase='UNKNOWN',reason='interrupted; never relaunch the same attempt' WHERE id=?1 AND phase='GRANTED'",[id])?;
            }
            "STAGED" => {
                if let Err(e) = finish(&mut a, p, id, &b) {
                    a.execute("UPDATE jobs SET phase='FAILED',reason='retention, verification or time fence' WHERE id=?1 AND phase='STAGED'",[id])?;
                    return Err(e);
                }
            }
            _ => (),
        }
        return status(p, id);
    }
    if paused(&a)? {
        return Err("OWNER_PAUSED".into());
    }
    if unsafe { libc::geteuid() } == 0 {
        return Err("UNPRIVILEGED_ACCOUNT_REQUIRED".into());
    }
    if a.query_row("SELECT count(*)>=128 FROM jobs", [], |r| {
        r.get::<_, bool>(0)
    })? {
        return Err("LOCAL_LAB_JOB_CAP".into());
    }
    let _ = cipher(p)?;
    let ttl = 5000i64;
    let w = connect(&p.join("worker.sqlite"), false)?;
    // A worker-side receipt without its authority record means uncertain history, not a fresh job.
    if w.query_row(
        "SELECT EXISTS(SELECT 1 FROM claims WHERE job=?1)",
        [id],
        |r| r.get::<_, bool>(0),
    )? || object(p, id).exists()
    {
        return Err("UNKNOWN_HISTORY".into());
    }
    if w.query_row(
        "SELECT EXISTS(SELECT 1 FROM claims WHERE released=0)",
        [],
        |r| r.get::<_, bool>(0),
    )? {
        return Err("UNRECONCILED_WORKER_CLAIM".into());
    }
    let inserted=a.execute("INSERT INTO jobs(id,phase,boot,compute_until) SELECT ?1,'GRANTED',?2,?3 WHERE (SELECT paused FROM control)=0",params![id,b,now()?+ttl])?;
    if inserted != 1 {
        return Err("OWNER_PAUSED".into());
    }
    cut("grant");
    w.execute(
        "INSERT INTO claims(job,boot,released) VALUES(?1,?2,0)",
        params![id, b],
    )?;
    cut("claim");
    let mut reaped = false;
    let result = worker::supervise(
        || {
            if live(&a, id, &b).map_err(|e| e.to_string())? {
                Ok(())
            } else {
                Err("CANCELLED_OR_EXPIRED".into())
            }
        },
        &mut reaped,
    );
    if reaped {
        w.execute("UPDATE claims SET released=1 WHERE job=?1", [id])?;
    }
    let res = (|| -> R<()> {
        let raw = result?;
        let digest = seal(p, id, &raw)?;
        cut("sealed");
        if unseal(p, id, &digest)? != raw {
            return Err("PRESTAGE_RESTORE_FAILED".into());
        }
        let tx = a.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let tm = now()?;
        let n=tx.execute("UPDATE jobs SET phase='STAGED',object_digest=?1,verify_until=?2 WHERE id=?3 AND phase='GRANTED' AND boot=?4 AND compute_until>?5 AND (SELECT paused FROM control)=0",params![digest,tm+120_000,id,b,tm])?;
        if n != 1 {
            return Err("STAGE_FENCED".into());
        }
        tx.commit()?;
        cut("staged");
        finish(&mut a, p, id, &b)
    })();
    if let Err(e) = res {
        a.execute("UPDATE jobs SET phase='FAILED',reason='execution, retention, verification or time fence' WHERE id=?1 AND phase IN('GRANTED','STAGED')",[id])?;
        return Err(e);
    }
    status(p, id)
}
pub fn cancel(p: &Path, id: &str) -> R<Value> {
    good_id(id)?;
    let a = auth(p)?;
    a.execute("UPDATE jobs SET phase='CANCELLED',reason='owner cancelled; process release recorded separately' WHERE id=?1 AND phase IN('GRANTED','STAGED')",[id])?;
    status(p, id)
}
pub fn set_paused(p: &Path, value: bool) -> R<Value> {
    let mut a = auth(p)?;
    let tx = a.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    tx.execute("UPDATE control SET paused=?1", [value])?;
    if value {
        tx.execute("UPDATE jobs SET phase='CANCELLED',reason='owner paused' WHERE phase IN('GRANTED','STAGED')",[])?;
    }
    tx.commit()?;
    Ok(json!({"paused":value,"sharing":"off","one_shot_consent_required":true}))
}
