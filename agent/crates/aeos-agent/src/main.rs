#![windows_subsystem = "windows"]

fn main() -> aeos_agent::Result<()> {
    aeos_agent::serve()
}
