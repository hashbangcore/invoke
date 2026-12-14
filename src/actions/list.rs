use anyhow::Result;

use super::util::{find_store, list_store};

pub fn now() -> Result<()> {
    let store = find_store()?;
    list_store(&store)
}
