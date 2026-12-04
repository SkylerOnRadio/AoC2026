mod dusty_shed;
use std::io;

fn main() -> io::Result<()> {
    dusty_shed::execute()?;
    Ok(())
}
