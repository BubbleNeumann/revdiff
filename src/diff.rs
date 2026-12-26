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

pub fn get_diff_by_filepath(filepath: &String) -> String {
    //
    let output = Command::new("git")
        .arg("diff")
        .arg(filepath)
        .output()
        .expect("oh no, coulndt get the diff for file");

    String::from_utf8_lossy(&output.stdout).into_owned()
}

// TODO we also need to append  the rest of the file to the diff
