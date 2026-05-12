use super::*;
use std::{
    collections::HashSet,
    io::{BufRead, BufReader, Read, Write},
    str::FromStr,
};

impl TxtRecords {
    /// Read txt data using someone that implements the std::io::Read.
    pub fn from_read<R: Read>(r: &mut R) -> Result<Self> {
        let mut buffer = String::new();
        let mut reader = BufReader::new(r);
        let mut records: Vec<Record> = vec![];
        let mut blocks: Vec<RecordEnum> = vec![];

        while reader.read_line(&mut buffer)? > 0 {
            if buffer.trim().is_empty() {
                if blocks.is_empty() {
                    continue;
                }
                if blocks.len() != 8 {
                    blocks.clear();
                    return Err(Error::Format("Incomplet record block".into()));
                }

                let record = from_blocks(&blocks)?;

                records.push(record);
                buffer.clear();
                blocks.clear();
                continue;
            }

            if buffer.trim().starts_with('#') {
                buffer.clear();
                continue;
            }

            let block: RecordEnum = buffer.parse()?;
            blocks.push(block);

            buffer.clear();
        }

        if !blocks.is_empty() {
            let record = from_blocks(&blocks)?;
            records.push(record);
        }

        Ok(TxtRecords(records))
    }

    /// Write txt data into someone that implements std::io::Write
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<()> {
        let mut writer = std::io::BufWriter::new(w);

        let records = &self.0;
        for (idx, r) in records.iter().enumerate() {
            writeln!(writer, "# Record {} ({})", idx + 1, r.op)?;
            writeln!(writer, "TX_ID: {}", r.id)?;
            writeln!(writer, "TX_TYPE: {}", r.op)?;
            writeln!(writer, "FROM_USER_ID: {}", r.from)?;
            writeln!(writer, "TO_USER_ID: {}", r.to)?;
            writeln!(writer, "AMOUNT: {}", r.amount)?;
            writeln!(writer, "TIMESTAMP: {}", r.timestamp)?;
            writeln!(writer, "STATUS: {}", r.status)?;
            writeln!(writer, "DESCRIPTION: \"{}\"", r.description)?;
            if idx != records.len() - 1 {
                writeln!(writer)?;
            }
        }

        writer.flush()?;
        Ok(())
    }
    //
}

enum RecordEnum {
    Id(u64),
    Op(Operation),
    From(u64),
    To(u64),
    Amount(u64),
    Timestamp(u64),
    Status(Status),
    Description(String),
}

impl RecordEnum {
    fn key(&self) -> String {
        match self {
            RecordEnum::Id(_) => "TX_ID".into(),
            RecordEnum::Op(_) => "TX_TYPE".into(),
            RecordEnum::From(_) => "FROM_USER_ID".into(),
            RecordEnum::To(_) => "TO_USER_ID".into(),
            RecordEnum::Amount(_) => "AMOUNT".into(),
            RecordEnum::Timestamp(_) => "TIMESTAMP".into(),
            RecordEnum::Status(_) => "STATUS".into(),
            RecordEnum::Description(_) => "DESCRIPTION".into(),
        }
    }
}

impl FromStr for RecordEnum {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        if s.is_empty() {
            return Err(Error::Format("Internal error".into()));
        }
        let parts: Vec<&str> = s.splitn(2, ":").collect();
        if parts.len() != 2 || parts[0].is_empty() || parts[1].trim().is_empty() {
            return Err(Error::Format("Wrong format".into()));
        }

        let val = parts[1].trim();

        match parts[0] {
            "TX_ID" => match val.parse() {
                Ok(id) => Ok(Self::Id(id)),
                Err(e) => Err(Error::Format(e.to_string())),
            },
            "TX_TYPE" => Ok(Self::Op(val.parse()?)),
            "FROM_USER_ID" => match val.parse() {
                Ok(from) => Ok(Self::From(from)),
                Err(e) => Err(Error::Format(e.to_string())),
            },
            "TO_USER_ID" => match val.parse() {
                Ok(to) => Ok(Self::To(to)),
                Err(e) => Err(Error::Format(e.to_string())),
            },
            "AMOUNT" => match val.parse() {
                Ok(amount) => Ok(Self::Amount(amount)),
                Err(e) => Err(Error::Format(e.to_string())),
            },
            "TIMESTAMP" => match val.parse() {
                Ok(t) => Ok(Self::Timestamp(t)),
                Err(e) => Err(Error::Format(e.to_string())),
            },
            "STATUS" => Ok(Self::Status(val.parse()?)),
            "DESCRIPTION" => Ok(Self::Description(val.trim_matches(|n| n == '"').into())),
            _ => Err(Error::Format("Wrong field name".into())),
        }
    }
}

fn from_blocks(b: &[RecordEnum]) -> Result<Record> {
    if b.len() != 8 {
        return Err(Error::Format("Incomplet record block".into()));
    }

    let mut fields = HashSet::new();
    for i in b {
        if !fields.insert(i.key()) {
            return Err(Error::Format(format!("Dublicate field: {}", i.key())));
        }
    }

    Ok(b.iter().fold(Record::default(), |mut acc, item| {
        match item {
            RecordEnum::Id(t) => acc.id = *t,
            RecordEnum::Op(t) => acc.op = t.to_owned(),
            RecordEnum::From(t) => acc.from = *t,
            RecordEnum::To(t) => acc.to = *t,
            RecordEnum::Amount(t) => acc.amount = *t,
            RecordEnum::Timestamp(t) => acc.timestamp = *t,
            RecordEnum::Status(t) => acc.status = t.to_owned(),
            RecordEnum::Description(t) => acc.description = t.to_owned(),
        }
        acc
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::fixture;
    use std::io::Cursor;

    static TXT: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/file.txt"));
    static TXT_1: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/file1.txt"));

    #[fixture]
    fn records() -> Vec<Record> {
        vec![
            Record {
                id: 1001,
                op: Operation::Deposit,
                from: 0,
                to: 501,
                amount: 50000,
                timestamp: 1672531200000,
                status: Status::Success,
                description: "Initial account funding".into(),
            },
            Record {
                id: 1002,
                op: Operation::Transfer,
                from: 501,
                to: 502,
                amount: 15000,
                timestamp: 1672534800000,
                status: Status::Failure,
                description: "Payment for services, invoice #123".into(),
            },
            Record {
                id: 1003,
                op: Operation::Withdrawal,
                from: 502,
                to: 0,
                amount: 1000,
                timestamp: 1672538400000,
                status: Status::Pending,
                description: "ATM withdrawal".into(),
            },
        ]
    }

    #[test]
    fn test_from_read() {
        let mut reader = Cursor::new(TXT_1.as_bytes());
        let records = records();

        let result = TxtRecords::from_read(&mut reader);
        let result = result.unwrap();

        assert_eq!(TxtRecords(records), result);
    }

    #[test]
    fn test_write_to() {
        let records = TxtRecords(records());

        let mut out = Cursor::new(Vec::new());
        let _ = records.write_to(&mut out);

        assert_eq!(TXT.as_bytes(), out.into_inner());
    }

    #[test]
    fn test_from_blocks_insufficient_field_number() {
        let err = from_blocks(&[RecordEnum::Id(10), RecordEnum::From(101)]).unwrap_err();
        assert!(matches!(err, Error::Format(_)));
    }

    #[test]
    fn test_from_blocks_dublicate_fields() {
        let err = from_blocks(&[
            RecordEnum::Id(10),
            RecordEnum::Id(11),
            RecordEnum::From(101),
            RecordEnum::Amount(1000),
            RecordEnum::Status(Status::Success),
            RecordEnum::Op(Operation::Deposit),
            RecordEnum::Timestamp(10000000),
            RecordEnum::Description("Some description".into()),
        ])
        .unwrap_err();
        assert!(matches!(err, Error::Format(_)));
    }
}
