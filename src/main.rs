mod t0;

use t0::window::WindowOpener;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    WindowOpener::new().process()
}
