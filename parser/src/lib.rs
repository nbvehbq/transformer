#![warn(missing_docs)]

//! This crate will help you to parse bank transaction into `Record`
//! The `Record` structure represent bank transaction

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

/// Represent supported formats & methods to transform
#[derive(Debug, Clone, PartialEq)]
pub enum Transform {
    /// Csv CSV (Comma-Separated Values) simply text format
    Csv,
    /// Txt text format with fields:value` divided by line breaks
    Txt,
    /// Bin list of transaction packet in binary format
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
    /// Transform from given format into Vec<Record>
    pub fn into_records<R: Read>(&self, r: &mut R) -> Result<Vec<Record>> {
        Ok(match self {
            Transform::Csv => CsvRecords::from_read(r)?.0,
            Transform::Txt => TxtRecords::from_read(r)?.0,
            Transform::Bin => BinRecords::from_read(r)?.0,
        })
    }

    /// Transform from Vec<Record> into given format
    pub fn from_records<W: Write>(&self, r: Vec<Record>, w: &mut W) -> Result<()> {
        match self {
            Transform::Csv => CsvRecords::write_to(&CsvRecords(r), w),
            Transform::Txt => TxtRecords::write_to(&TxtRecords(r), w),
            Transform::Bin => BinRecords::write_to(&BinRecords(r), w),
        }
    }
}

/// Represent Transaction object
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
        let mut field_count: usize = 0;

        for (i, val) in s.trim().splitn(8, ',').enumerate() {
            field_count += 1;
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
        if field_count < 7 {
            return Err(Error::Format("Unexpected fields count".into()));
        }

        Ok(r)
    }
}

#[derive(PartialEq, Debug, Clone, Default)]
enum Operation {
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

#[derive(PartialEq, Debug, Clone, Default)]
enum Status {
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
    use std::io::Cursor;

    use super::*;
    use rstest::{fixture, rstest};

    static CSV: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/file.csv"));
    static TXT: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/file.txt"));
    static BIN: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/file.bin"));

    #[test]
    fn test_transform_from_str() {
        let csv = Transform::from_str("csv").unwrap();
        let txt = Transform::from_str("txt").unwrap();
        let bin = Transform::from_str("bin").unwrap();

        assert_eq!(csv, Transform::Csv);
        assert_eq!(txt, Transform::Txt);
        assert_eq!(bin, Transform::Bin);
        assert!(Transform::from_str("bad").is_err());
    }

    #[test]
    fn test_operation_from_str() {
        let deposit = Operation::from_str("DEPOSIT").unwrap();
        let transfer = Operation::from_str("TRANSFER").unwrap();
        let withdrawal = Operation::from_str("WITHDRAWAL").unwrap();

        assert_eq!(deposit, Operation::Deposit);
        assert_eq!(transfer, Operation::Transfer);
        assert_eq!(withdrawal, Operation::Withdrawal);
        assert!(Operation::from_str("UNKNOWN").is_err());
    }

    #[test]
    fn test_status_from_str() {
        let success = Status::from_str("SUCCESS").unwrap();
        let failure = Status::from_str("FAILURE").unwrap();
        let pending = Status::from_str("PENDING").unwrap();

        assert_eq!(success, Status::Success);
        assert_eq!(failure, Status::Failure);
        assert_eq!(pending, Status::Pending);
        assert!(Status::from_str("UNKNOWN").is_err());
    }

    #[test]
    fn test_record_from_str() {
        assert!(matches!(
            Record::from_str("bad_id,,,,,,"),
            Err(Error::Format(_))
        ));
        assert!(matches!(
            Record::from_str("100,bad_op,,,,,"),
            Err(Error::Format(_))
        ));
        assert!(matches!(
            Record::from_str("100,TRANSFER,bad_to,,,,"),
            Err(Error::Format(_))
        ));
        assert!(matches!(
            Record::from_str("100,TRANSFER,0,bad_from,,,"),
            Err(Error::Format(_))
        ));
        assert!(matches!(
            Record::from_str("100,TRANSFER,0,100,bad_amount,,"),
            Err(Error::Format(_))
        ));
        assert!(matches!(
            Record::from_str("100,TRANSFER,0,100,100,1672538400000,,,"),
            Err(Error::Format(_))
        ));
        assert!(matches!(
            Record::from_str("100,TRANSFER"),
            Err(Error::Format(_))
        ));
    }

    #[rstest]
    #[case(Transform::Csv, Cursor::new(CSV.as_bytes()))]
    #[case(Transform::Txt, Cursor::new(TXT.as_bytes()))]
    #[case(Transform::Bin, Cursor::new(BIN))]
    fn test_transform_into_records(#[case] tr: Transform, #[case] mut r: Cursor<&[u8]>) {
        assert!(tr.into_records(&mut r).is_ok());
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

    #[rstest]
    #[case(Transform::Csv)]
    #[case(Transform::Txt)]
    #[case(Transform::Bin)]
    fn test_transform_from_records(#[case] tr: Transform, records: Vec<Record>) {
        let mut c = Cursor::new(Vec::new());
        assert!(tr.from_records(records, &mut c).is_ok());
    }
}
