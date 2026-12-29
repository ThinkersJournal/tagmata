// SPDX-License-Identifier: MIT OR Apache-2.0
const ID: tagmata::Identity = tagmata::identity!();

fn main() -> std::process::ExitCode {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("{ID}");
        return tagmata::Exit::Ok.into();
    }
    println!("usage: hello --version\n{}", ID.about());
    tagmata::Exit::Usage.into()
}
