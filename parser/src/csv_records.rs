use super::*;
use std::io::{BufRead, BufReader, Read, Write};

const HEADER: &str = "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION";

impl CsvRecords {
    /// Read csv data using someone that implements the std::io::Read.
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

    /// Write csv data into someone that implements std::io::Write
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<()> {
        let mut writer = std::io::BufWriter::new(w);

        write!(writer, "{HEADER}")?;
        let records = &self.0;
        for record in records {
            write!(writer, "\n{}", record)?;
        }

        writer.flush()?;
        Ok(())
    }
    //
}

#[cfg(test)]
mod tests {
    use rstest::fixture;
    use std::io::Cursor;

    use super::*;

    #[fixture]
    fn csv_file() -> String {
        [
            "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION",
            "1001,DEPOSIT,0,501,50000,1672531200000,SUCCESS,\"Initial account funding\"",
            "1002,TRANSFER,501,502,15000,1672534800000,FAILURE,\"Payment for services, invoice #123\"",
            "1003,WITHDRAWAL,502,0,1000,1672538400000,PENDING,\"ATM withdrawal\"",
        ].join("\n")
    }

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
    fn test_record_from_string() {
        let line = "1001,DEPOSIT,0,501,50000,1672531200000,SUCCESS,\"Initial account funding\"";

        let record: Record = line.parse().unwrap();
        println!("{:#?}", record);
        assert_eq!(record.id, 1001);
        assert_eq!(record.op, Operation::Deposit);
        assert_eq!(record.from, 0);
        assert_eq!(record.to, 501);
        assert_eq!(record.amount, 50000);
        assert_eq!(record.timestamp, 1672531200000);
        assert_eq!(record.status, Status::Success);
        assert_eq!(record.description, "Initial account funding");
    }

    #[test]
    fn test_record_to_string() {
        let line = "1001,DEPOSIT,0,501,50000,1672531200000,SUCCESS,\"Initial account funding\"";

        let record = Record {
            id: 1001,
            op: Operation::Deposit,
            from: 0,
            to: 501,
            amount: 50000,
            timestamp: 1672531200000,
            status: Status::Success,
            description: "Initial account funding".into(),
        };

        assert_eq!(record.to_string(), line);
    }

    #[test]
    fn test_from_read() {
        let mut reader = Cursor::new(csv_file());
        let records = records();

        let result = CsvRecords::from_read(&mut reader);
        let result = result.unwrap();

        assert_eq!(CsvRecords(records), result);
    }

    #[test]
    fn test_write_to() {
        let records = CsvRecords(records());
        let csv = csv_file();

        let mut out = Cursor::new(Vec::new());
        let _ = records.write_to(&mut out);
        assert_eq!(csv.as_bytes(), out.into_inner());
    }
}
