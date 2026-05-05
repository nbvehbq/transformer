mod bin_records;
mod csv_records;
mod error;
mod record;
mod transform;
mod txt_records;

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

#[derive(Ord, PartialOrd, Eq, Debug, Default, PartialEq, Clone)]
pub struct Record {
    id: u64,
    op: String,
    from: u64,
    to: u64,
    amount: u64,
    timestamp: u64,
    status: String,
    description: String,
}

// TODO: implement iner type
// pub enum Operation {
//     Deposit,
//     Transfer,
//     Withdrawal,
// }
// TODO:
// pub enum Status {
//     Success,
//     Failure,
//     Pending,
// }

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
        assert_eq!(record.op, "DEPOSIT");
        assert_eq!(record.to, 501);
        assert_eq!(record.amount, 50000);
        assert_eq!(record.description, "Initial account funding");
    }

    #[test]
    fn test_record_to_string() {
        let line = "1001,DEPOSIT,0,501,50000,1672531200000,SUCCESS,\"Initial account funding\"";

        let record = Record {
            id: 1001,
            op: "DEPOSIT".into(),
            from: 0,
            to: 501,
            amount: 50000,
            timestamp: 1672531200000,
            status: "SUCCESS".into(),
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
                    op: "DEPOSIT".into(),
                    from: 0,
                    to: 501,
                    amount: 50000,
                    timestamp: 1672531200000,
                    status: "SUCCESS".into(),
                    description: "Initial account funding".into(),
                },
                Record {
                    id: 1002,
                    op: "TRANSFER".into(),
                    from: 501,
                    to: 502,
                    amount: 15000,
                    timestamp: 1672534800000,
                    status: "FAILURE".into(),
                    description: "Payment for services, invoice #123".into(),
                },
                Record {
                    id: 1003,
                    op: "WITHDRAWAL".into(),
                    from: 502,
                    to: 0,
                    amount: 1000,
                    timestamp: 1672538400000,
                    status: "PENDING".into(),
                    description: "ATM withdrawal".into(),
                }
            ]),
            result
        );
    }
}
