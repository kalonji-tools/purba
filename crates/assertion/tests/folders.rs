use purba_assertion::Rewrite;
use pyo3::Python;
use pyo3::types::PyAnyMethods;
use std::fs;
use std::path::{Path, PathBuf};

/// An empty folder for the test `name`.
fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).expect("the test empties its folder");
    }
    fs::create_dir_all(&folder).expect("the test makes its folder");
    folder
}

/// Makes the folder of each of `packages` a package of `root`.
fn package(root: &Path, packages: &[&str]) {
    for package in packages {
        let folder = root.join(package);
        fs::create_dir_all(&folder).expect("the test makes a package");
        fs::write(folder.join("__init__.py"), "").expect("the test writes a package");
    }
}

#[test]
fn a_module_takes_its_name_from_its_base_folder() {
    let root = folder("names");
    package(
        &root,
        &[
            "whole",
            "outer",
            "outer/inner",
            "gap",
            "my-tests",
            "1st",
            "prüfung",
        ],
    );
    // The module, its base folder, its package and its name.
    let cases = [
        ("flat/test_flat.py", "flat", "", "test_flat"),
        ("whole/test_whole.py", "", "whole", "whole.test_whole"),
        (
            "outer/inner/test_deep.py",
            "",
            "outer.inner",
            "outer.inner.test_deep",
        ),
        ("gap/unit/test_gap.py", "gap/unit", "", "test_gap"),
        ("my-tests/test_dashed.py", "my-tests", "", "test_dashed"),
        ("1st/test_digit.py", "1st", "", "test_digit"),
        (
            "prüfung/test_accent.py",
            "",
            "prüfung",
            "prüfung.test_accent",
        ),
    ];
    let source = Rewrite::of_source("value = 1\n", &[]).expect("the source parses");
    Python::initialize();
    Python::attach(|py| {
        let sys = py.import("sys").unwrap();
        for (module, base, package, name) in cases {
            let path = root.join(module);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            // The folder of a module that belongs to a package is no base folder.
            let inner = path.parent().unwrap().to_str().unwrap().to_owned();
            let base = root
                .join(base)
                .to_str()
                .unwrap()
                .trim_end_matches('/')
                .to_owned();

            let loaded = purba_assertion::load(py, &path, &source).expect("the module loads");

            let held = |attribute: &str| -> String {
                let module = loaded.module();
                let mut held = module.as_any().clone();
                for part in attribute.split('.') {
                    held = held.getattr(part).unwrap();
                }
                held.extract().unwrap()
            };
            assert_eq!(held("__name__"), name, "the name of {module}");
            assert_eq!(held("__package__"), package, "the package of {module}");
            assert_eq!(
                held("__spec__.name"),
                name,
                "the name in the spec of {module}"
            );
            assert_eq!(
                held("__file__"),
                path.to_str().unwrap(),
                "the file of {module}"
            );
            let folders: Vec<String> = sys.getattr("path").unwrap().extract().unwrap();
            assert_eq!(folders.first(), Some(&base), "the base folder of {module}");
            assert_eq!(
                folders.contains(&inner),
                package.is_empty(),
                "the folder of {module} is on sys.path when it is the base folder"
            );
        }
    });
}
