use fastra_core::local_control::{Failure, Reply, MAX_REPLY};
use std::io::{self, Write};

pub fn encode_reply(reply: &Reply) -> Vec<u8> {
    struct Bounded(Vec<u8>);
    impl Write for Bounded {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            if b.len() > MAX_REPLY - self.0.len() {
                return Err(io::Error::other("reply limit"));
            }
            self.0.extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut out = Bounded(Vec::new());
    if serde_json::to_writer(&mut out, reply).is_err() {
        serde_json::to_vec(&Reply::failure(
            reply.runtime_id.clone(),
            Failure::new("capacity"),
        ))
        .unwrap()
    } else {
        out.0
    }
}
