use abi_stable::std_types::{RString, RVec, ROption};
use anyrun_plugin::*;
use std::{os::unix::raw::ino_t, process::Command};


fn is_process_running(name: &str) -> bool {
    let output = Command::new("pgrep")
        .arg(name)
        .output();

    if let Ok(output) = output {
        output.status.success()
    } else {
        false
    }
}


#[init]
fn init(config_dir: RString) {
  // Your initialization code. This is run in another thread.
  // The return type is the data you want to share between functions
}

#[info]
fn info() -> PluginInfo {
  PluginInfo {
    name: "Demo".into(),
    icon: "help-about".into(), // Icon from the icon theme
  }
}

#[get_matches]
fn get_matches(input: RString) -> RVec<Match> {
    let mut r = vec![];
    if is_process_running("/usr/bin/translateLocally") {
        return r.into();
    }
    if &input[0..2] == ":t" {
        let cmd = Command::new("sh")
            .args(["-c", format!("echo \"{}\" | /usr/bin/translateLocally -m en-es-tiny", &input[2..]).as_str()]).output();
        if let Ok(traduccion) = cmd {
            if traduccion.status.success() {
                r.push(Match {
                    title: String::from_utf8_lossy(&traduccion.stdout).into(),
                    icon: ROption::RSome("translator".into()),
                    use_pango: false,
                    description: ROption::RSome("Traduccion a español".into()),
                    id: ROption::RNone,
                });
            }
        }
    }
    r.into()
}

#[handler]
fn handler(selection: Match) -> HandleResult {
  // Handle the selected match and return how anyrun should proceed
  HandleResult::Close
}