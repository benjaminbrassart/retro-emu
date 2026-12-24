use std::{
    process,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

mod backend;
mod display;

fn main() -> process::ExitCode {
    if let Err(err) = retroemu() {
        eprintln!("retro-emu: {err:#}");
        process::ExitCode::FAILURE
    } else {
        process::ExitCode::SUCCESS
    }
}

fn retroemu() -> anyhow::Result<()> {
    let args = std::env::args().skip(1).collect::<Box<[_]>>();

    // Check args
    if args.is_empty() || args.len() > 2 {
        anyhow::bail!("wrong number of arguments");
    }

    let cartridge = backend::mbc::load_cartridge_path(&args[0])?;

    drop(args);

    let index: i32 = 10;
    let (tx, rx) = mpsc::channel::<i32>();
    let pause = Arc::new(AtomicBool::new(false));
    let paused_emu = Arc::clone(&pause);

    thread::spawn(move || {
        let mut emulator = backend::emulator::Emulator::new(cartridge);

        emulator.run();
    });

    thread::spawn(move || {
        let mut count: i32 = 0;
        while count < index {
            if paused_emu.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(10));
                continue;
            }
            count += 1;
            println!("count: {}", count);
            if tx.send(count).is_err() {
                break;
            } // send value of count
            thread::sleep(Duration::from_millis(500));
        }
    });

    display::create_window(rx, pause);

    Ok(())
}
