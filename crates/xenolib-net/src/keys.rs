//! A host's keys (XenoNet's network reference, section 3), from `xenolib-id`:
//! an Ed25519 key that signs frames and an X25519 key that frames are
//! sealed to, in one owner-only file, `<state>/network/host.key`.

pub use xenolib_id::keys::{write_private, HostKey, PublicKeys};
