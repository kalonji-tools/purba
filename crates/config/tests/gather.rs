use purba_config::{Dial, Gather, Project};

/// A dial for the test: a whole number under `workers`, 1 by default.
static WORKERS: Dial<i64> = Dial::new("workers", read_workers, || 1);

/// A dial for the test: a whole number under `timeout`, 60 by default.
static TIMEOUT: Dial<i64> = Dial::new("timeout", read_timeout, || 60);

fn read_workers(value: &toml::Value) -> Result<i64, Vec<String>> {
    value
        .as_integer()
        .ok_or_else(|| vec!["workers under [tool.purba] is not a number".to_owned()])
}

fn read_timeout(value: &toml::Value) -> Result<i64, Vec<String>> {
    value
        .as_integer()
        .ok_or_else(|| vec!["timeout under [tool.purba] is not a number".to_owned()])
}

/// A gather over the table under `[tool.purba]` that `text` holds.
fn gather(text: &str) -> Gather {
    Gather::new(Project::new(text.parse().expect("the test writes TOML")))
}

#[test]
fn with_no_refusal_and_no_unknown_key_the_gather_gives_each_value() {
    let mut gather = gather("workers = 4");
    let workers = gather.take(&WORKERS);
    let timeout = gather.take(&TIMEOUT);

    assert_eq!(
        gather.finish((workers, timeout)),
        Ok((4, 60)),
        "the project's value of one dial, and the default of the other"
    );
}

#[test]
fn the_words_of_each_refusal_come_in_the_order_taken_then_each_unknown_key() {
    let mut gather = gather(
        r#"
timeout = "long"
worker = 1
workers = "four"
"#,
    );
    let workers = gather.take(&WORKERS);
    let timeout = gather.take(&TIMEOUT);

    assert_eq!(
        gather.finish((workers, timeout)),
        Err(vec![
            "workers under [tool.purba] is not a number".to_owned(),
            "timeout under [tool.purba] is not a number".to_owned(),
            "worker under [tool.purba] is no setting of purba; the nearest is workers".to_owned(),
        ]),
        "workers is taken first, though timeout sorts first in the table"
    );
}

#[test]
fn the_key_of_a_dial_that_is_not_taken_is_unknown() {
    let mut gather = gather("timeout = 5\nworkers = 2");
    let workers = gather.take(&WORKERS);

    assert_eq!(
        gather.finish(workers),
        Err(vec![
            "timeout under [tool.purba] is no setting of purba".to_owned()
        ]),
        "only a dial that the gather took owns its key, and workers is far from timeout"
    );
}
