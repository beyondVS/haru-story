use std::{error::Error, io};

pub mod key_store;
pub mod storage;

pub type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

pub(crate) fn verify(label: &str, condition: bool) -> Result {
    if !condition {
        return Err(io::Error::other(label).into());
    }
    Ok(())
}

pub(crate) fn verify_step(report: &mut impl FnMut(&str), label: &str, condition: bool) -> Result {
    verify(label, condition)?;
    report(label);
    Ok(())
}
