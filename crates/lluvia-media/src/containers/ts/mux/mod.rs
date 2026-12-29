// There are two demux modes:
// * Given a continuous stream, demux as the stream is read.
//   * Internal demux state is dynamic
// * Given a full byte array, demux the whole.
//   * I can seek packets at any index
//   * State changes can be static after parsing

use bytes::Bytes;

use crate::containers::ts::{packet_view, PacketView, PACKET_SIZE};

pub struct Demux {
    data: Bytes,

    packets: Vec<PacketView>,
}

impl Demux {
    pub fn new(raw_data: Vec<u8>) -> Self {
        // let len = data.len();

        let data = Bytes::from_owner(raw_data);

        let total_packets = data.len() / PACKET_SIZE;
        let mut packets: Vec<PacketView> = Vec::with_capacity(total_packets);

        for i in 0..total_packets {
            let packet_slice = data.slice(i * PACKET_SIZE..(i + 1) * PACKET_SIZE);
            let packet_view = PacketView::new(packet_slice);

            packets.push(packet_view);
        }

        Self { data, packets }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_read_file() -> Result<(), String> {
        let bytes_vec = std::fs::read("../../../local/sample.ts").map_err(|e| e.to_string())?;

        let demux = Demux::new(bytes_vec);

        // then, I can ask for the PAT, PMT, etc
        // or for all packets of a given PID
        // let PAT = demux.PAT();

        Ok(())
    }
}
