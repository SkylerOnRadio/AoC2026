mod dusty_shed;
mod fulminating_farmland;
use std::io;

fn main() -> io::Result<()> {
    dusty_shed::execute()?;
    fulminating_farmland::execute()?;
    Ok(())
}
