# Security boundary

This is an offline, synthetic fixture lab, not a secure multi-user service. Run as an unprivileged owner on a local Linux x86-64 filesystem, with a trusted project binary and OS. Do **not** upload private data or keys to an issue. Never expose this CLI through a shell bridge or general job-execution API.

## What the local proof enforces

* No network listener, discovery, job upload, external command selection or dynamic workload loading. Inputs are fixed unsigned integers. All fixture runs require an explicit one-shot option.
* Worker process receives a cleared environment. Linux sets a parent-death signal, no-new-privileges, a two-second CPU-time limit, 128 MiB address-space limit, zero file/core size and bounded file descriptors. Before generating its rows the compiled worker installs an architecture-specific syscall allowlist: write to stdout, exit, exit_group. The supervisor bounds the pipe and reaps the child. Only a confirmed reap is recorded as release; an ambiguous claim blocks future worker admission.
* Separate authority and worker SQLite journals on local disk, WAL / FULL / foreign keys checked on each connection. Fixed one-attempt ID, strict stage expiry, a separate bounded verify window, compare-and-set publication, and a live authenticated read. An old uncertain grant is never relaunched automatically.
* A new owner-only state directory holds an owner-only key and encrypted objects, outside Git. Each artifact uses the established RustCrypto XChaCha20-Poly1305 implementation with an OS-generated nonce and the local job ID as authenticated associated data. Frozen ciphertext digest, exact cleartext oracle and reader health are checked separately.

## Not enforced or promised

Any process running as the same OS user (or root) can read the owner key, replace the binary, modify the journals or copy decrypted data. Same-account process separation is **not** independent key custody. This local key format is not the proposed remote envelope protocol. No distributed key grants, storage redundancy, secure deletion, anti-rollback service, signed release chain or independent owner/reader identities are claimed. Losing the key loses access. Do not use backups to restore live authority; uncertain views cannot reissue work.

The fixture is foreground and fixed-size, not permission to run a background donor at 25% CPU. RLIMIT_CPU is a cumulative bound, not CPU rate control. Cgroup, scratch-quota, battery, thermal, power and reclaim qualification remain outstanding. No hardware energy meter or physical throughput benchmark ships here. The prototype caps its lab journal at 128 jobs and one active process in a state directory; separate state directories are independent labs, **not** a device-wide capacity ledger.

The next two-host stage requires an owner-controlled custodian, established recipient-key envelopes, per-attempt/boot/object/expiry binding, online authorization at redemption, separate reader and verifier permits, persistent configuration quarantine, and withdrawal/recovery drills. Nothing in this build permits a remote grant.
