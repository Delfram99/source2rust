use source2rust_sdk::prelude::*;

// SAFETY: Only the test cdylib exports this probe. The first call creates
// a local with a destructor. After destruction try_with returns AccessError.
#[unsafe(no_mangle)]
pub extern "C" fn fixture_tls_alive() -> bool {
    thread_local! {
        static THREAD: std::thread::Thread = std::thread::current();
    }
    THREAD.try_with(|_| ()).is_ok()
}

plugin! {
    name: "TLS fixture",
    version: "1",
    author: "Source2Rust",
    description: "Exercise Rust thread cleanup across a real library unload.",

    fn on_load(hot_reload: bool) -> bool {
        // The first pass exercises a pthread key alone. The second also
        // initializes native TLS destructors and joins the Tokio workers.
        let _ = std::thread::current();
        if hot_reload {
            drop(tasks::run(std::future::pending::<()>()));
        }
        true
    }
}
