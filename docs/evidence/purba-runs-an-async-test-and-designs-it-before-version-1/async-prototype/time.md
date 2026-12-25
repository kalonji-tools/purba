| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `main-sync1` | 276.0 ± 6.3 |  |  |
| `main-sync3` | 568.4 ± 9.9 | +105.9% | (2.1x slower) |
| `proto-sync1` | 285.7 ± 7.7 | +3.5% |  |
| `proto-sync3` | 555.5 ± 4.2 | +101.3% | (2.0x slower) |
| `proto-async1` | 506.3 ± 10.4 | +83.4% | (1.8x slower) |
| `proto-bare1` | 3177.6 ± 49.0 | +1051.2% | (11.5x slower) |
| `proto-async3-late` | 1270.2 ± 23.2 | +360.2% | (4.6x slower) |
| `proto-async3-early` | 792.4 ± 22.0 | +187.1% | (2.9x slower) |
