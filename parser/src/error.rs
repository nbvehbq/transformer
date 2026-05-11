/// This is alias for core Result to Result with own Error types
pub type Result<T> = core::result::Result<T, Error>;

/// Define own Error
#[derive(Debug)]
pub enum Error {
    /// Error with description
    Format(String),
    /// Map Io error into own Error
    Io(std::io::Error),
    /// Map TryFromSliceError into own Error
    Slice(std::array::TryFromSliceError),
    /// Map Utf8Error into own Error
    Convert(std::str::Utf8Error),
}

impl core::fmt::Display for Error {
    fn fmt(&self, fmt: &mut core::fmt::Formatter) -> core::result::Result<(), core::fmt::Error> {
        write!(fmt, "{self:?}")
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Io(err)
    }
}

impl From<std::array::TryFromSliceError> for Error {
    fn from(err: std::array::TryFromSliceError) -> Self {
        Error::Slice(err)
    }
}

impl From<std::str::Utf8Error> for Error {
    fn from(err: std::str::Utf8Error) -> Self {
        Error::Convert(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    #[test]
    fn test_from_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err: Error = io_err.into();

        assert!(matches!(err, Error::Io(_)));
        assert_eq!(
            err.to_string(),
            "Io(Custom { kind: NotFound, error: \"file not found\" })"
        );
    }

    #[test]
    fn test_from_slice_error() {
        let too_short: &[u8] = &[1, 2, 3];
        let res: core::result::Result<[u8; 4], _> = too_short.try_into();
        let slice_err = res.unwrap_err();
        let err: Error = slice_err.into();

        assert!(matches!(err, Error::Slice(_)));
    }

    #[test]
    fn test_from_convert_error() {
        let invalid_utf8 = vec![0, 159, 146, 150];
        let convert_error = str::from_utf8(&invalid_utf8).unwrap_err();
        let err = convert_error.into();

        assert!(matches!(err, Error::Convert(_)));
    }
}
