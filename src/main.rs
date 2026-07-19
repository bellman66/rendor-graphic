use crate::common::application_runner::ApplicationRunner;

mod t0;
mod t1;
pub mod common;
mod t2;
mod t3;
mod t4;
mod t5;
mod t6;
mod t7;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 인자가 없으면 최신 단계 실행: cargo run -- t0 처럼 단계를 지정
    let stage = "t7";

    match stage {
        "t0" => t0::window::WindowOpener::run(),
        "t1" => t1::app::App::run(),
        "t2" => t2::app::App::run(),
        "t3" => t3::app::App::run(),
        "t4" => t4::app::App::run(),
        "t5" => t5::app::App::run(),
        "t6" => t6::app::App::run(),
        "t7" => t7::app::App::run(),
        other => {
            eprintln!("unknown stage: {other} (available: t0, t1)");
            std::process::exit(2);
        },
    }
}
