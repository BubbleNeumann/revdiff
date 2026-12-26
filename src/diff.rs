use std::process::Command;

pub fn get_changed_files() -> String {
    let output = Command::new("git")
        .arg("diff")
        .arg("--name-only")
        .output()
        .expect("error: no git");

    let git_diff = String::from_utf8_lossy(&output.stdout).into_owned();
    git_diff
}

// fn get_file_structure() {}
