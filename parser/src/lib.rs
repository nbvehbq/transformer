mod bin_records;
mod csv_records;
mod error;
mod txt_records;

use std::str::FromStr;
use std::{fmt, io::Read, io::Write};

pub use self::error::{Error, Result};

#[derive(Debug, PartialEq, Default)]
struct CsvRecords(Vec<Record>);

#[derive(Debug, PartialEq, Default)]
struct TxtRecords(Vec<Record>);

#[derive(Debug, PartialEq, Default)]
struct BinRecords(Vec<Record>);

#[derive(Debug, Clone)]
pub enum Transform {
    Csv,
    Txt,
    Bin,
}

impl FromStr for Transform {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "csv" => Ok(Transform::Csv),
            "txt" => Ok(Transform::Txt),
            "bin" => Ok(Transform::Bin),
            _ => Err(Error::Format("Unsuported input/output format".into())),
        }
    }
}

impl Transform {
    pub fn into_records<R: Read>(&self, r: &mut R) -> Result<Vec<Record>> {
        Ok(match self {
            Transform::Csv => CsvRecords::from_read(r)?.0,
            Transform::Txt => TxtRecords::from_read(r)?.0,
            Transform::Bin => BinRecords::from_read(r)?.0,
        })
    }

    pub fn from_records<W: Write>(&self, r: Vec<Record>, w: &mut W) -> Result<()> {
        match self {
            Transform::Csv => CsvRecords::write_to(&CsvRecords(r), w),
            Transform::Txt => TxtRecords::write_to(&TxtRecords(r), w),
            Transform::Bin => BinRecords::write_to(&BinRecords(r), w),
        }
    }
}

#[derive(Debug, Default, PartialEq, Clone)]
pub struct Record {
    id: u64,
    op: Operation,
    from: u64,
    to: u64,
    amount: u64,
    timestamp: u64,
    status: Status,
    description: String,
}

impl fmt::Display for Record {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{},{},{},{},{},{},{},\"{}\"",
            self.id,
            self.op,
            self.from,
            self.to,
            self.amount,
            self.timestamp,
            self.status,
            self.description
        )
    }
}

impl FromStr for Record {
    type Err = Error;
    fn from_str(s: &str) -> core::result::Result<Self, Self::Err> {
        let mut r = Self::default();

        for (i, val) in s.trim().splitn(8, ',').enumerate() {
            match i {
                0 => match val.parse() {
                    Ok(id) => r.id = id,
                    Err(e) => Err(Error::Format(e.to_string()))?,
                },
                1 => match val.parse() {
                    Ok(op) => r.op = op,
                    Err(e) => Err(e)?,
                },
                2 => match val.parse() {
                    Ok(from) => r.from = from,
                    Err(e) => Err(Error::Format(e.to_string()))?,
                },
                3 => match val.parse() {
                    Ok(to) => r.to = to,
                    Err(e) => Err(Error::Format(e.to_string()))?,
                },
                4 => match val.parse() {
                    Ok(amount) => r.amount = amount,
                    Err(e) => Err(Error::Format(e.to_string()))?,
                },
                5 => match val.parse() {
                    Ok(t) => r.timestamp = t,
                    Err(e) => Err(Error::Format(e.to_string()))?,
                },
                6 => match val.parse() {
                    Ok(s) => r.status = s,
                    Err(e) => Err(Error::Format(e.to_string()))?,
                },
                7 => r.description = val.trim_matches(|c| c == '"').into(),
                _ => Err(Error::Format("Wrong format".into()))?,
            }
        }
        Ok(r)
    }
}

#[derive(PartialEq, Debug, Clone, Default)]
pub enum Operation {
    #[default]
    Deposit,
    Transfer,
    Withdrawal,
}

impl FromStr for Operation {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "DEPOSIT" => Ok(Operation::Deposit),
            "TRANSFER" => Ok(Operation::Transfer),
            "WITHDRAWAL" => Ok(Operation::Withdrawal),
            _ => Err(Error::Format("Unsuported operation".into())),
        }
    }
}

impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Operation::Deposit => write!(f, "DEPOSIT"),
            Operation::Transfer => write!(f, "TRANSFER"),
            Operation::Withdrawal => write!(f, "WITHDRAWAL"),
        }
    }
}

impl From<&Operation> for u8 {
    fn from(value: &Operation) -> Self {
        match value {
            Operation::Deposit => 0,
            Operation::Transfer => 1,
            Operation::Withdrawal => 2,
        }
    }
}

impl From<u8> for Operation {
    fn from(value: u8) -> Self {
        match value {
            0 => Operation::Deposit,
            1 => Operation::Transfer,
            _ => Operation::Withdrawal,
        }
    }
}

#[derive(Ord, PartialEq, PartialOrd, Eq, Debug, Clone, Default)]
pub enum Status {
    #[default]
    Success,
    Failure,
    Pending,
}

impl FromStr for Status {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "SUCCESS" => Ok(Status::Success),
            "FAILURE" => Ok(Status::Failure),
            "PENDING" => Ok(Status::Pending),
            _ => Err(Error::Format(format!("Unsuported status `{}`", s))),
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Status::Success => write!(f, "SUCCESS"),
            Status::Failure => write!(f, "FAILURE"),
            Status::Pending => write!(f, "PENDING"),
        }
    }
}

impl From<&Status> for u8 {
    fn from(value: &Status) -> Self {
        match value {
            Status::Success => 0,
            Status::Failure => 1,
            Status::Pending => 2,
        }
    }
}

impl From<u8> for Status {
    fn from(value: u8) -> Self {
        match value {
            0 => Status::Success,
            1 => Status::Failure,
            _ => Status::Pending,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufReader, Cursor};

    use super::*;

    #[test]
    fn test_record_from_string() {
        let line = "1001,DEPOSIT,0,501,50000,1672531200000,SUCCESS,\"Initial account funding\"";

        let record: Record = line.parse().unwrap();
        println!("{:#?}", record);
        assert_eq!(record.id, 1001);
        assert_eq!(record.op, Operation::Deposit);
        assert_eq!(record.to, 501);
        assert_eq!(record.amount, 50000);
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

        println!("{record}");
        assert_eq!(record.to_string(), line);
    }

    #[test]
    fn test_csvrecords_from_reader() {
        let mut reader = BufReader::new(Cursor::new(
            [
            "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION",
            "1001,DEPOSIT,0,501,50000,1672531200000,SUCCESS,\"Initial account funding\"",
            "1002,TRANSFER,501,502,15000,1672534800000,FAILURE,\"Payment for services, invoice #123\"",
            "1003,WITHDRAWAL,502,0,1000,1672538400000,PENDING,\"ATM withdrawal\"",
        ].join("\n"),
        ));

        let result = CsvRecords::from_read(&mut reader);
        let result = result.unwrap();

        assert_eq!(
            CsvRecords(vec![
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
                }
            ]),
            result
        );
    }
}
