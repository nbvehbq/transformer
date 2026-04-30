use super::*;
use std::{
    io::{BufRead, BufReader, Read, Write},
    ops::Deref,
    str::FromStr,
};

impl Deref for TxtRecords {
    type Target = Vec<Record>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl TxtRecords {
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

        let record = from_blocks(&blocks)?;
        records.push(record);

        Ok(TxtRecords(records))
    }

    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<()> {
        let mut writer = std::io::BufWriter::new(w);

        let records = &self.0;
        for (idx, r) in records.iter().enumerate() {
            writeln!(writer, "# Record {} ({})", idx + 1, r.op.to_lowercase())?;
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
    Op(String),
    From(u64),
    To(u64),
    Amount(u64),
    Timestamp(u64),
    Status(String),
    Description(String),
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
            "TX_TYPE" => Ok(Self::Op(val.into())),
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
            "STATUS" => Ok(Self::Status(val.into())),
            "DESCRIPTION" => Ok(Self::Description(val.trim_matches(|n| n == '"').into())),
            _ => Err(Error::Format("Wrong format".into())),
        }
    }
}

fn from_blocks(b: &[RecordEnum]) -> Result<Record> {
    if b.len() != 8 {
        return Err(Error::Format("Incomplet record block".into()));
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
