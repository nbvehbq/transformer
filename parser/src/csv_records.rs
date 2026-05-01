use super::*;
use std::{
    io::{BufRead, BufReader, Read, Write},
    ops::Deref,
};

const HEADER: &str = "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION";

impl Deref for CsvRecords {
    type Target = Vec<Record>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl CsvRecords {
    pub fn from_read<R: Read>(r: &mut R) -> Result<Self> {
        let mut buffer = String::new();
        let mut reader = BufReader::new(r);
        let mut records: Vec<Record> = vec![];

        let mut h = String::new();
        reader.read_line(&mut h)?;
        if HEADER != h.trim() {
            return Err(Error::Format("Wrong header".into()));
        };

        while reader.read_line(&mut buffer)? > 0 {
            let record: Record = buffer.parse()?;
            records.push(record);
            buffer.clear();
        }

        Ok(CsvRecords(records))
    }

    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<()> {
        let mut writer = std::io::BufWriter::new(w);

        writeln!(writer, "{HEADER}")?;
        let records = &self.0;
        for record in records {
            writeln!(writer, "{}", record)?;
        }

        writer.flush()?;
        Ok(())
    }
    //
}
