// Standalone Windows GUI fixture. Store received bytes beside this executable.
// Never interpret incoming shell scripts or use them as local paths.
use std::{env, fs, io::Write};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetConsoleWindow() -> *mut std::ffi::c_void;
}

fn main() {
    let dir = env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .join("mock-output");
    fs::create_dir_all(&dir).unwrap();
    let mut log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("calls.txt"))
        .unwrap();
    let args: Vec<_> = env::args().skip(1).collect();
    let console = unsafe { !GetConsoleWindow().is_null() };
    writeln!(log, "console={console} {args:?}").unwrap();
    let df = "Filesystem 1K-blocks Used Available Use% Mounted on\ndisk 500000 100 499900 1% .";
    if args == ["version"] {
        println!("Android Debug Bridge version 1.0.41\nVersion GUI-fixture");
    } else if args == ["devices", "-l"] {
        println!("List of devices attached\nfixture device usb:1");
    } else {
        assert_eq!(args.len(), 5);
        assert_eq!(args[..4], ["-s", "fixture", "shell", "-T"]);
        let s = &args[4];
        if s.contains("printf") {
            println!("DМои фильмы\0V1234-ABCD\0\0END\0{df}");
        } else if s.contains("cat >") {
            let index = s
                .split("cat > ")
                .nth(1)
                .unwrap()
                .split('/')
                .nth(1)
                .unwrap()
                .get(..5)
                .unwrap()
                .parse::<u32>()
                .unwrap();
            let mut file = fs::File::create_new(dir.join(format!("{index}.bin"))).unwrap();
            println!(
                "{}",
                std::io::copy(&mut std::io::stdin(), &mut file).unwrap()
            );
        } else if s.contains("df -k") {
            println!("{df}")
        } else if s.contains("echo published") {
            println!("published")
        } else if s.contains("echo ready") {
            println!("ready")
        } else {
            panic!("Unexpected command")
        }
    }
}
