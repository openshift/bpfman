pub(crate) const RTDIR_FS_TC_INGRESS: &str = "/sys/fs/bpf/bpfman/tc-ingress";
pub(crate) const RTDIR_FS_XDP: &str = "/sys/fs/bpf/bpfman/xdp";
pub(crate) const RTDIR_FS_TC_EGRESS: &str = "/sys/fs/bpf/bpfman/tc-egress";
mod basic;
mod e2e;
mod error;
mod utils;
