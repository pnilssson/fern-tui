use std::path::Path;

use crate::Error;
use crate::run::remote;

pub fn pull(root: &Path) -> Result<(), Error> {
    remote(root, &["pull", "--ff-only", "--quiet"])?;

    Ok(())
}
