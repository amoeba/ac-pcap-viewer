use common::PacketParser;
use common::compression::decompress;
use std::io::Write;

const PCAP: &[u8] = include_bytes!("../../../static/example.pcap");

fn gzip(data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), Default::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn zstd(data: &[u8]) -> Vec<u8> {
    ruzstd::encoding::compress_to_vec(data, ruzstd::encoding::CompressionLevel::Fastest)
}

#[test]
fn leaves_uncompressed_data_alone() {
    assert_eq!(&*decompress(PCAP).unwrap(), PCAP);
    assert_eq!(&*decompress(&[]).unwrap(), &[] as &[u8]);
}

#[test]
fn decompresses_every_part_of_a_file() {
    let (a, b) = PCAP.split_at(PCAP.len() / 2);
    for compress in [gzip, zstd] {
        assert_eq!(&*decompress(&compress(PCAP)).unwrap(), PCAP);
        let parts = [compress(a), compress(b)].concat();
        assert_eq!(&*decompress(&parts).unwrap(), PCAP);
    }
}

#[test]
fn reports_cut_off_data() {
    for compress in [gzip, zstd] {
        let data = compress(PCAP);
        assert!(decompress(&data[..data.len() / 2]).is_err());
    }
}

#[test]
fn parses_compressed_captures() {
    let count = |data: &[u8]| {
        let (packets, messages, _) = PacketParser::new().parse_pcap_bytes(data).unwrap();
        (packets.len(), messages.len())
    };
    let expected = count(PCAP);
    assert!(expected.1 > 0);
    assert_eq!(count(&gzip(PCAP)), expected);
    assert_eq!(count(&zstd(PCAP)), expected);
}
