use std::fs;
use std::path::Path;
use std::process::Output;

use super::{
    assert_success, create_temp_dir, parse_json_stdout, repo_root, run_mycel_in_dir, TempDir,
};

/// Simulator reports are keyed by test ID. Each invocation under test needs its
/// own output directory, including when nextest runs tests in separate processes.
pub struct SimWorkspace(TempDir);

impl SimWorkspace {
    pub fn new(prefix: &str) -> Self {
        let dir = create_temp_dir(prefix);
        let source = repo_root();
        fs::copy(source.join("Cargo.toml"), dir.path().join("Cargo.toml"))
            .expect("workspace manifest should copy");
        for path in [
            "fixtures",
            "sim/peers",
            "sim/topologies",
            "sim/tests",
            "sim/reports",
        ] {
            copy_inputs(&source.join(path), &dir.path().join(path));
        }
        Self(dir)
    }

    pub fn path(&self) -> &Path {
        self.0.path()
    }

    pub fn run(&self, args: &[&str]) -> Output {
        run_mycel_in_dir(self.path(), args)
    }

    pub fn generate_report(&self, case: &str) -> String {
        let target = format!("sim/tests/{case}.example.json");
        let output = self.run(&["sim", "run", &target, "--json"]);
        assert_success(&output);
        parse_json_stdout(&output)["report_path"]
            .as_str()
            .expect("report_path should be a string")
            .to_owned()
    }
}

fn copy_inputs(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).expect("fixture directory should be created");
    for entry in fs::read_dir(source).expect("fixture directory should be readable") {
        let entry = entry.expect("fixture entry should load");
        let path = entry.path();
        if path.ends_with("sim/reports/out") || path.ends_with("sim/peers/.tmp") {
            continue;
        }
        let dest = destination.join(entry.file_name());
        if entry.file_type().expect("file type should load").is_dir() {
            copy_inputs(&path, &dest);
        } else {
            fs::copy(&path, &dest)
                .unwrap_or_else(|err| panic!("failed to copy {}: {err}", path.display()));
        }
    }
}
