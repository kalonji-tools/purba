# What the setting does

It gives the number that the random values of a run come from: what a test, a fixture or a module draws from Python's `random`, numpy, Faker and the like. A run with the same number draws the same values again. Without the setting, each run picks a new number, from 0 to 4294967295. It does not change which tests run, or their order.
