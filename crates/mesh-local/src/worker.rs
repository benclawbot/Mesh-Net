//! Only the compiled-in integer adapter is allowed. No shell, plugins, arbitrary input or sockets.
use mesh_core::FIXTURE_ROWS;
use std::{
    io::{self, Read},
    os::unix::process::CommandExt,
    process::{Command, Stdio},
    thread,
    time::Duration,
};
pub fn worker() -> ! {
    if install_filter().is_err() {
        std::process::exit(69)
    }
    // After the filter: no allocation or library calls that require another syscall.
    let mut buf = [0_u8; 512 * 8];
    let mut first = 0u32;
    while first < FIXTURE_ROWS {
        let count = (FIXTURE_ROWS - first).min(512);
        for j in 0..count {
            let i = first + j;
            let k = j as usize * 8;
            buf[k..k + 4].copy_from_slice(&i.to_le_bytes());
            let v = ((17 * u64::from(i) + 3) % 65521) as u32;
            buf[k + 4..k + 8].copy_from_slice(&v.to_le_bytes());
        }
        let mut done = 0usize;
        let n = count as usize * 8;
        while done < n {
            // SAFETY: the fixed buffer is live; the kernel may only consume the indicated slice.
            let written = unsafe { libc::write(1, buf[done..n].as_ptr().cast(), n - done) };
            if written <= 0 {
                unsafe { libc::_exit(2) }
            }
            done += written as usize;
        }
        first += count
    }
    unsafe { libc::_exit(0) }
}
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn install_filter() -> io::Result<()> {
    // Classic BPF over struct seccomp_data, Linux x86-64 only. Wrong arch/syscalls die;
    // only write(stdout, ...) and exit/exit_group are permitted. No exec, filesystem or network.
    const LD: u16 = 0x20;
    const EQ: u16 = 0x15;
    const RET: u16 = 0x06;
    const fn op(code: u16, jt: u8, jf: u8, k: u32) -> libc::sock_filter {
        libc::sock_filter { code, jt, jf, k }
    }
    let mut filter = [
        op(LD, 0, 0, 4),
        op(EQ, 1, 0, 0xc000003e),
        op(RET, 0, 0, libc::SECCOMP_RET_KILL_PROCESS),
        op(LD, 0, 0, 0),
        op(EQ, 0, 3, libc::SYS_write as u32),
        op(LD, 0, 0, 16),
        op(EQ, 3, 0, 1),
        op(RET, 0, 0, libc::SECCOMP_RET_KILL_PROCESS),
        op(EQ, 1, 0, libc::SYS_exit as u32),
        op(EQ, 0, 1, libc::SYS_exit_group as u32),
        op(RET, 0, 0, libc::SECCOMP_RET_ALLOW),
        op(RET, 0, 0, libc::SECCOMP_RET_KILL_PROCESS),
    ];
    let prog = libc::sock_fprog {
        len: filter.len() as u16,
        filter: filter.as_mut_ptr(),
    };
    // SAFETY: filter memory remains live throughout prctl; kernel copies it on installation.
    if unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) } != 0
        || unsafe {
            libc::prctl(
                libc::PR_SET_SECCOMP,
                libc::SECCOMP_MODE_FILTER,
                &prog as *const _,
            )
        } != 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn install_filter() -> io::Result<()> {
    Err(io::Error::other("UNQUALIFIED_PLATFORM"))
}
pub(super) fn supervise<F: FnMut() -> Result<(), String>>(
    mut permitted: F,
    reaped: &mut bool,
) -> Result<Vec<u8>, String> {
    #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
    {
        return Err("UNQUALIFIED_PLATFORM".into());
    }
    permitted()?;
    let parent = std::process::id() as libc::pid_t;
    let mut command = Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
    command
        .arg("__fixture_worker")
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    // SAFETY: pre_exec uses only fixed OS syscalls; no memory allocation on the success path.
    unsafe {
        command.pre_exec(move || {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0 || libc::getppid() != parent
            {
                return Err(io::Error::from_raw_os_error(libc::ECANCELED));
            }
            for (resource, n) in [
                (libc::RLIMIT_CPU, 2),
                (libc::RLIMIT_AS, 128 * 1024 * 1024),
                (libc::RLIMIT_CORE, 0),
                (libc::RLIMIT_FSIZE, 0),
                (libc::RLIMIT_NOFILE, 32),
            ] {
                let lim = libc::rlimit {
                    rlim_cur: n,
                    rlim_max: n,
                };
                if libc::setrlimit(resource, &lim) != 0 {
                    return Err(io::Error::last_os_error());
                }
            }
            if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = command
        .spawn()
        .map_err(|e| format!("SUPERVISOR_START: {e}"))?;
    let out = child.stdout.take().ok_or("PIPE_MISSING")?;
    let reader = thread::spawn(move || {
        let mut b = vec![];
        out.take(FIXTURE_ROWS as u64 * 8 + 1)
            .read_to_end(&mut b)
            .map(|_| b)
    });
    let exit = loop {
        if let Err(e) = permitted() {
            let _ = child.kill();
            *reaped = child.wait().is_ok();
            let _ = reader.join();
            return Err(e);
        }
        match child.try_wait() {
            Ok(Some(st)) => {
                *reaped = true;
                break st;
            }
            Ok(None) => thread::sleep(Duration::from_millis(2)),
            Err(e) => {
                let _ = child.kill();
                *reaped = child.wait().is_ok();
                return Err(e.to_string());
            }
        }
    };
    let bytes = reader
        .join()
        .map_err(|_| "PIPE_THREAD")?
        .map_err(|e| e.to_string())?;
    if !exit.success() {
        return Err("FIXTURE_WORKER_FAILED_OR_UNSUPPORTED".into());
    }
    if bytes.len() != FIXTURE_ROWS as usize * 8 {
        return Err("FIXTURE_OUTPUT_BOUND".into());
    }
    Ok(bytes)
}
