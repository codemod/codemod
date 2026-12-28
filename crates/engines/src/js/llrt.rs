//! LLRT's modules, by the names that the program gives them.

use llrt_modules::module_builder::ModuleBuilder;
use llrt_modules::{
    abort, assert, buffer, child_process, console, crypto, events, exceptions, fetch, fs, module,
    os, path, perf_hooks, process, stream_web, string_decoder, timers, tty, url, util, zlib,
};

/// `require` and `module`, which every isolate has, and `names`: their
/// globals, in this order, and what code can import.
pub(super) fn modules(names: &[String]) -> Result<ModuleBuilder, String> {
    let mut all = ModuleBuilder::new()
        .with_global(module::init)
        .with_module(module::ModuleModule);
    for name in names {
        all = match name.as_str() {
            "abort" => all.with_global(abort::init),
            "assert" => all.with_module(assert::AssertModule),
            "buffer" => all
                .with_global(buffer::init)
                .with_module(buffer::BufferModule),
            "child_process" => all.with_module(child_process::ChildProcessModule),
            "console" => all
                .with_global(console::init)
                .with_module(console::ConsoleModule),
            "crypto" => all
                .with_global(crypto::init)
                .with_module(crypto::CryptoModule),
            "events" => all
                .with_global(events::init)
                .with_module(events::EventsModule),
            "exceptions" => all.with_global(exceptions::init),
            "fetch" => all.with_global(fetch::init),
            "fs" => all
                .with_module(fs::FsPromisesModule)
                .with_module(fs::FsModule),
            "os" => all.with_module(os::OsModule),
            "path" => all.with_module(path::PathModule),
            "perf_hooks" => all
                .with_global(perf_hooks::init)
                .with_module(perf_hooks::PerfHooksModule),
            "process" => all
                .with_global(process::init)
                .with_module(process::ProcessModule),
            "stream_web" => all
                .with_global(stream_web::init)
                .with_module(stream_web::StreamWebModule),
            "string_decoder" => all.with_module(string_decoder::StringDecoderModule),
            "timers" => all
                .with_global(timers::init)
                .with_module(timers::TimersModule),
            "tty" => all.with_module(tty::TtyModule),
            "url" => all.with_global(url::init).with_module(url::UrlModule),
            "util" => all.with_global(util::init).with_module(util::UtilModule),
            "zlib" => all.with_module(zlib::ZlibModule),
            _ => return Err(format!("the runtime has no module {name}")),
        };
    }
    Ok(all)
}
