use core::fmt;
use std::str::FromStr;

use super::*;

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
                    Err(_) => Err(Error::Format("parse field id error".into()))?,
                },
                1 => r.op = val.into(),
                2 => match val.parse() {
                    Ok(from) => r.from = from,
                    Err(_) => Err(Error::Format("parse field from error".into()))?,
                },
                3 => match val.parse() {
                    Ok(to) => r.to = to,
                    Err(_) => Err(Error::Format("parse field to error".into()))?,
                },
                4 => match val.parse() {
                    Ok(amount) => r.amount = amount,
                    Err(_) => Err(Error::Format("parse field amount error".into()))?,
                },
                5 => match val.parse() {
                    Ok(t) => r.timestamp = t,
                    Err(_) => Err(Error::Format("parse field timestamp error".into()))?,
                },
                6 => r.status = val.into(),
                7 => r.description = val.trim_matches(|c| c == '"').into(),
                _ => Err(Error::Format("Wrong format".into()))?,
            }
        }
        Ok(r)
    }
}
