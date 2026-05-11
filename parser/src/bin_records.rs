use super::*;
use std::io::{Read, Write};

const HEADER: [u8; 4] = *b"YPBN";

impl BinRecords {
    /// Read binary data using someone that implements the std::io::Read.
    pub fn from_read<R: Read>(r: &mut R) -> Result<Self> {
        let mut buffer = Vec::new();
        let mut records: Vec<Record> = vec![];

        r.read_to_end(&mut buffer)?;
        while buffer.len() > 4 {
            if buffer[..4] != HEADER {
                buffer = buffer[1..].to_vec();
                continue;
            }

            let (record, next) = from_binary(&buffer[4..])?;
            buffer = buffer[next..].to_vec();

            records.push(record);
        }

        if records.is_empty() {
            return Err(Error::Format("Wrong format (missing header)".into()));
        }

        Ok(BinRecords(records))
    }

    /// Write binary data into someone that implements std::io::Write
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<()> {
        let mut writer = std::io::BufWriter::new(w);
        let mut out: Vec<u8> = Vec::new();

        let records = &self.0;
        for r in records {
            out.write_all(&r.id.to_be_bytes())?;
            let op = u8::from(&r.op);
            out.write_all(&op.to_be_bytes())?;
            out.write_all(&r.from.to_be_bytes())?;
            out.write_all(&r.to.to_be_bytes())?;
            out.write_all(&r.amount.to_be_bytes())?;
            out.write_all(&r.timestamp.to_be_bytes())?;
            let status = u8::from(&r.status);
            out.write_all(&status.to_be_bytes())?;

            let description = format!("\"{}\"", r.description);
            let len = description.len() as u32;
            out.write_all(&len.to_be_bytes())?;
            out.write_all(description.as_bytes())?;

            let len = out.len() as u32;
            writer.write_all(&HEADER)?;
            writer.write_all(&len.to_be_bytes())?;
            writer.write_all(&out)?;

            out.clear();
        }

        writer.flush()?;
        Ok(())
    }
}

fn from_binary(b: &[u8]) -> Result<(Record, usize)> {
    const MIN_PAYLOAD_LEN: usize = 45;

    let (len, rest) = b.split_at(4);
    let length = u32::from_be_bytes(len.try_into()?);
    if length as usize > b.len() {
        return Err(Error::Format("Record block to large".into()));
    }

    let (payload, _) = rest.split_at(length as usize);
    if payload.len() < MIN_PAYLOAD_LEN {
        return Err(Error::Format("Unexpected payload length".into()));
    }

    let id = u64::from_be_bytes(payload[..=7].try_into()?);
    let op = payload[8];
    let from = u64::from_be_bytes(payload[9..=16].try_into()?);
    let to = u64::from_be_bytes(payload[17..=24].try_into()?);
    let amount = u64::from_be_bytes(payload[25..=32].try_into()?);
    let timestamp = u64::from_be_bytes(payload[33..=40].try_into()?);
    let status = payload[41];
    let len = u32::from_be_bytes(payload[42..=MIN_PAYLOAD_LEN].try_into()?);
    let desc = if len == 0 {
        ""
    } else {
        if payload.len() < len as usize + MIN_PAYLOAD_LEN {
            return Err(Error::Format("Unexpected payload length".into()));
        }
        std::str::from_utf8(&payload[46..46 + len as usize])?
    };

    Ok((
        Record {
            id,
            op: op.into(),
            from,
            to,
            amount,
            timestamp,
            status: status.into(),
            description: desc.trim_matches(|c| c == '"').into(),
        },
        4 + length as usize,
    ))
}

#[cfg(test)]
mod tests {
    use rstest::fixture;
    use std::io::Cursor;

    use super::*;

    #[fixture]
    fn bins() -> [[u8; 71]; 2] {
        [
            [
                0x59, 0x50, 0x42, 0x4E, 0x00, 0x00, 0x00, 0x3F, 0x00, 0x03, 0x8D, 0x7E, 0xA4, 0xC6,
                0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7F, 0xFF, 0xFF,
                0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x64, 0x00,
                0x00, 0x01, 0x7C, 0x38, 0x94, 0xFA, 0x60, 0x01, 0x00, 0x00, 0x00, 0x11, 0x22, 0x52,
                0x65, 0x63, 0x6F, 0x72, 0x64, 0x20, 0x6E, 0x75, 0x6D, 0x62, 0x65, 0x72, 0x20, 0x31,
                0x22,
            ],
            [
                0x59, 0x50, 0x42, 0x4E, 0x00, 0x00, 0x00, 0x3F, 0x00, 0x03, 0x8D, 0x7E, 0xA4, 0xC6,
                0x80, 0x01, 0x01, 0x7F, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F, 0xFF, 0xFF,
                0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC8, 0x00,
                0x00, 0x01, 0x7C, 0x38, 0x95, 0xE4, 0xC0, 0x02, 0x00, 0x00, 0x00, 0x11, 0x22, 0x52,
                0x65, 0x63, 0x6F, 0x72, 0x64, 0x20, 0x6E, 0x75, 0x6D, 0x62, 0x65, 0x72, 0x20, 0x32,
                0x22,
            ],
        ]
    }

    #[fixture]
    fn records() -> Vec<Record> {
        vec![
            Record {
                id: 1000000000000000,
                op: Operation::Deposit,
                from: 0,
                to: 9223372036854775807,
                amount: 100,
                timestamp: 1633036860000,
                status: Status::Failure,
                description: "Record number 1".into(),
            },
            Record {
                id: 1000000000000001,
                op: Operation::Transfer,
                from: 9223372036854775807,
                to: 9223372036854775807,
                amount: 200,
                timestamp: 1633036920000,
                status: Status::Pending,
                description: "Record number 2".into(),
            },
        ]
    }

    #[test]
    fn test_from_binary_len_to_short() {
        let bin = &[0x00, 0x00, 0x00, 0x01, 0xff];

        let result = from_binary(&bin[..]);
        let err = result.unwrap_err();

        assert!(matches!(err, Error::Format(_)));
    }
    #[test]

    fn test_from_binary_len_to_short2() {
        let bin = &[
            0x00, 0x00, 0x00, 0x30, 0x00, 0x03, 0x8D, 0x7E, 0xA4, 0xC6, 0x80, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7F, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
            0xFF, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x64, 0x00, 0x00, 0x01, 0x7C, 0x38,
            0x94, 0xFA, 0x60, 0x01, 0x00, 0x00, 0x00, 0x11, 0x22, 0x52,
        ];

        let result = from_binary(&bin[..]);
        let err = result.unwrap_err();

        assert!(matches!(err, Error::Format(_)));
    }

    #[test]
    fn test_from_binary() {
        let bin = bins()[0];
        let rec = records();

        let result = from_binary(&bin[4..]);
        let result = result.unwrap();

        assert_eq!(result.0, rec[0]);
    }

    #[test]
    fn test_from_read() {
        let binary = bins();
        let mut buffer = Cursor::new(binary.as_flattened());
        let records = records();

        let result = BinRecords::from_read(&mut buffer);
        let result = result.unwrap();
        assert_eq!(result, BinRecords(records));
    }

    #[test]
    fn test_write_to() {
        let records = BinRecords(records());
        let bin = bins();
        let expected = bin.as_flattened();

        let mut out = Cursor::new(Vec::new());
        let _ = records.write_to(&mut out);
        assert_eq!(expected, out.into_inner());
    }
}
