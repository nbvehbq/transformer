use std::{io::Read, io::Write, str::FromStr};

use super::*;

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
