use libc::{c_char, c_int, pid_t, posix_spawn_file_actions_t, posix_spawnattr_t};
use prost::Message;
use rust_bear_proto::minibear::schema;
use std::env;
use std::ffi::CStr;
use std::fmt;
use std::io::{self, Write};
use std::os::unix::net::UnixStream;
use which::which;

fn get_full_compiler_path(exec: &str) -> String {
    match which(exec) {
        Ok(path) => path
            .to_str()
            .map(|s| s.to_string())
            .unwrap_or(exec.to_string()),
        Err(_) => exec.to_string(),
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use libc::{dlsym, RTLD_NEXT};

    macro_rules! intercept {
        (
            fn $name:ident(
                $( $arg:ident : $argty:ty ),* $(,)?
            ) -> $ret:ty {
                capture($argv:ident);
            }

        ) => {
            #[no_mangle]
            unsafe extern "C" fn $name( $( $arg : $argty ),* ) -> $ret{
                type Type =
                fn($( $argty ),*) -> $ret;
                    let val = dlsym(RTLD_NEXT, format!("{}\0",stringify!($name)).as_bytes().as_ptr() as *const c_char);
                let function: Type = std::mem::transmute(val);

                let _ = send_command(Command::new($argv));
                function($($arg),*)
            }
        };
    }

    intercept!(
        fn posix_spawn(
            pid: *const pid_t,
            path: *const c_char,
            file_actions: *const posix_spawn_file_actions_t,
            attrp: *const posix_spawnattr_t,
            argv: *const *mut c_char,
            envp: *const *mut c_char,
        ) -> c_int {
            capture(argv);
        }
    );
    intercept!(
        fn execve(
            path: *const c_char,
            argv: *const *mut c_char,
            envp: *const *mut c_char,
        ) -> c_int {
            capture(argv);
        }
    );

    intercept!(
        fn execveat(
            dfd: c_int,
            path: *const c_char,
            argv: *const *mut c_char,
            envp: *const *mut c_char,
            flags: c_int,
        ) -> c_int {
            capture(argv);
        }
    );
}

// dyld swaps each original for its replacement, like LD_PRELOAD symbol overriding on Linux.
#[cfg(target_os = "macos")]
mod macos {
    use super::*;
    use libc::c_void;

    #[repr(C)]
    struct Interpose {
        replacement: *const c_void,
        original: *const c_void,
    }
    unsafe impl Sync for Interpose {}

    #[used]
    #[link_section = "__DATA,__interpose"]
    static INTERPOSE: [Interpose; 2] = [
        Interpose {
            replacement: hooked_posix_spawn as *const c_void,
            original: libc::posix_spawn as *const c_void,
        },
        Interpose {
            replacement: hooked_execve as *const c_void,
            original: libc::execve as *const c_void,
        },
    ];

    unsafe extern "C" fn hooked_posix_spawn(
        pid: *mut pid_t,
        path: *const c_char,
        file_actions: *const posix_spawn_file_actions_t,
        attrp: *const posix_spawnattr_t,
        argv: *const *mut c_char,
        envp: *const *mut c_char,
    ) -> c_int {
        let _ = send_command(Command::new(argv));
        libc::posix_spawn(pid, path, file_actions, attrp, argv, envp)
    }

    unsafe extern "C" fn hooked_execve(
        path: *const c_char,
        argv: *const *mut c_char,
        envp: *const *mut c_char,
    ) -> c_int {
        let _ = send_command(Command::new(argv));
        libc::execve(path, argv.cast(), envp.cast())
    }
}

fn send_command(command: Command) -> io::Result<()> {
    let mut connecton = get_uds_connection()?;
    let current_path = env::current_dir()?;
    let val: schema::SearchRequest = schema::SearchRequest {
        args: command.argv,
        path: current_path.to_string_lossy().to_string(),
    };

    let _ = connecton.write_all(&val.encode_to_vec()[..])?;
    let _ = connecton.shutdown(std::net::Shutdown::Both)?;
    Ok(())
}

fn get_uds_connection() -> io::Result<UnixStream> {
    let path =
        env::var("_MINIBEAR_SOCKET").map_err(|e| io::Error::new(io::ErrorKind::NotFound, e))?;

    UnixStream::connect(path)
}

struct Command {
    argv: Vec<String>,
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.argv.join(" "))
    }
}

impl Command {
    unsafe fn new(commands: *const *mut c_char) -> Command {
        let mut data: Vec<String> = Vec::new();
        let mut pointer = commands;
        let mut counter = 0;
        while !pointer.read().is_null() {
            let cstring = CStr::from_ptr(pointer.read());
            if counter == 0 {
                data.push(get_full_compiler_path(cstring.to_string_lossy().as_ref()));
            } else {
                data.push(cstring.to_string_lossy().into_owned());
            }

            pointer = pointer.add(1);
            counter += 1;
        }

        Command { argv: data }
    }
}
