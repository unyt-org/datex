use crate::network::com_hub::errors::SignatureValidationError;
use crate::prelude::*;
use strum::Display;
use thiserror::Error;

#[derive(Debug, Display, Error)]
pub enum DXBHeaderParsingError {
    InsufficientLength,
    InvalidMagicNumber,
}

#[derive(Debug)]
pub enum DXBBlockParseError {
    IOError(String),
    ParseError(binrw::Error),
    IllegalState,
    MissingSignature,
    SignatureValidationError(SignatureValidationError),
}

impl From<SignatureValidationError> for DXBBlockParseError {
    fn from(err: SignatureValidationError) -> Self {
        DXBBlockParseError::SignatureValidationError(err)
    }
}

impl From<binrw::Error> for DXBBlockParseError {
    fn from(err: binrw::Error) -> Self {
        DXBBlockParseError::ParseError(err)
    }
}

impl From<String> for DXBBlockParseError {
    fn from(err: String) -> Self {
        DXBBlockParseError::IOError(err)
    }
}
