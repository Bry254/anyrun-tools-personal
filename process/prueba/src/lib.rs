use abi_stable::std_types::{RString, RVec, ROption};
use anyrun_plugin::*;
use std::{io::Seek, os::unix::raw::ino_t, process::Command};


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


fn copy(text: &str){
    let _ = Command::new("/usr/bin/wl-copy")
        .arg(text)
        .output();
}   



#[init]
fn init(config_dir: RString) {
  // Your initialization code. This is run in another thread.
  // The return type is the data you want to share between functions
}

#[info]
fn info() -> PluginInfo {
  PluginInfo {
    name: "Pid".into(),
    icon: "monitor".into(), // Icon from the icon theme
  }
}

#[get_matches]
fn get_matches(input: RString) -> RVec<Match> {
    let mut r = vec![];
    if is_process_running("/home/brayan/apps/wfctl") {
        return  r.into();
    }
    if &input[0..3] == "pid" {
        let cmd = Command::new("/home/brayan/apps/wfctl").arg("ls").output();
        if let Ok(pids) = cmd {
            if pids.status.success() {
                let apps = String::from_utf8_lossy(&pids.stdout);
                for app in apps.split("\n") {
                    let data :Vec<String> = app.split(":").map(String::from).collect();
                    if data.last().unwrap() == " toplevel" {
                        let names = format!("{}: {}", data[2], data[3]);
                        r.push(Match {
                            title: names.as_str().into(),
                            icon: ROption::RSome("monitor".into()),
                            use_pango: false,
                            description: ROption::RSome(data[1].as_str().into()),
                            id: ROption::RNone,
                        });
                    }
                }
            }
        }
    }
    r.into()
}

#[handler]
fn handler(selection: Match) -> HandleResult {
    return HandleResult::Copy(selection.description.unwrap().into_bytes());
}