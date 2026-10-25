## Map endpoint body instructions per operation

The ratio is RSX divided by mo:fast. Less than one favors RSX.

### 100 entries

| Operation | mo:fast | RSX retained | RSX stable | Retained / fast | Stable / fast |
|---|---:|---:|---:|---:|---:|
| build | 3,971.5 | 76,179.1 | 84,011.4 | 19.18× | 21.15× |
| get-single | 2,200.0 | 115,463.0 | 200,103.0 | 52.48× | 90.96× |
| get-distinct32 | 2,166.2 | 15,902.6 | 21,365.4 | 7.34× | 9.86× |
| get-distinct64 | 2,388.9 | 14,332.8 | 18,527.4 | 6.00× | 7.76× |
| get-repeated64 | 1,508.0 | 14,192.5 | 18,400.9 | 9.41× | 12.20× |
| miss32 | 1,417.0 | 13,163.3 | 17,886.9 | 9.29× | 12.62× |
| append32 | 3,785.8 | 87,853.8 | 91,519.8 | 23.21× | 24.17× |
| replace32 | 2,513.2 | 77,750.2 | 82,823.2 | 30.94× | 32.96× |
| remove32 | 3,238.2 | 126,760.4 | 133,476.2 | 39.14× | 41.22× |

### 10,000 entries

| Operation | mo:fast | RSX retained | RSX stable | Retained / fast | Stable / fast |
|---|---:|---:|---:|---:|---:|
| build | 7,662.6 | 128,475.8 | 130,367.9 | 16.77× | 17.01× |
| get-single | 642,954.0 | 276,016.0 | 361,731.0 | 0.43× | 0.56× |
| get-distinct32 | 74,614.7 | 59,342.7 | 65,305.2 | 0.80× | 0.88× |
| get-distinct64 | 42,279.6 | 46,643.0 | 51,087.5 | 1.10× | 1.21× |
| get-repeated64 | 12,262.0 | 15,258.7 | 20,464.4 | 1.24× | 1.67× |
| miss32 | 47,274.5 | 34,509.2 | 40,224.3 | 0.73× | 0.85× |
| append32 | 77,403.8 | 158,172.2 | 166,394.0 | 2.04× | 2.15× |
| replace32 | 115,064.9 | 178,388.9 | 185,898.3 | 1.55× | 1.62× |
| remove32 | 135,810.2 | 269,147.0 | 279,979.2 | 1.98× | 2.06× |

### 100,000 entries

| Operation | mo:fast | RSX retained | RSX stable | Retained / fast | Stable / fast |
|---|---:|---:|---:|---:|---:|
| build | 29,280.7 | 160,769.0 | 163,543.2 | 5.49× | 5.59× |
| get-single | 1,123,595.0 | 770,996.0 | 616,746.0 | 0.69× | 0.55× |
| get-distinct32 | 322,671.2 | 176,887.3 | 184,019.1 | 0.55× | 0.57× |
| get-distinct64 | 225,165.8 | 140,739.8 | 146,617.4 | 0.63× | 0.65× |
| get-repeated64 | 20,403.0 | 30,995.0 | 33,434.4 | 1.52× | 1.64× |
| miss32 | 87,784.5 | 54,511.0 | 51,156.7 | 0.62× | 0.58× |
| append32 | 125,850.3 | 206,057.8 | 206,149.6 | 1.64× | 1.64× |
| replace32 | 393,502.5 | 364,573.7 | 372,897.8 | 0.93× | 0.95× |
| remove32 | 467,047.3 | 517,586.5 | 528,346.4 | 1.11× | 1.13× |

## Queue endpoint body instructions per operation

The ratio is RSX divided by mo:fast. Less than one favors RSX.

### 100 entries

| Operation | mo:fast | RSX retained | RSX stable | Retained / fast | Stable / fast |
|---|---:|---:|---:|---:|---:|
| build | 617.2 | 7,115.6 | 8,363.2 | 11.53× | 13.55× |
| push-single | 1,558.0 | 184,277.0 | 344,013.0 | 118.28× | 220.80× |
| push32 | 622.3 | 10,666.0 | 15,468.2 | 17.14× | 24.85× |
| push64 | 606.2 | 7,930.3 | 10,112.8 | 13.08× | 16.68× |
| pop-single | 1,720.0 | 184,320.0 | 345,196.0 | 107.16× | 200.70× |
| pop32 | 575.5 | 10,342.3 | 15,315.1 | 17.97× | 26.61× |
| pop64 | 556.9 | 7,515.3 | 9,942.6 | 13.50× | 17.85× |

### 10,000 entries

| Operation | mo:fast | RSX retained | RSX stable | Retained / fast | Stable / fast |
|---|---:|---:|---:|---:|---:|
| build | 624.3 | 5,909.7 | 5,860.3 | 9.47× | 9.39× |
| push-single | 1,558.0 | 354,977.0 | 516,785.0 | 227.84× | 331.70× |
| push32 | 622.3 | 15,678.9 | 20,478.4 | 25.19× | 32.91× |
| push64 | 606.2 | 10,443.3 | 12,623.0 | 17.23× | 20.82× |
| pop-single | 1,720.0 | 184,301.0 | 345,192.0 | 107.15× | 200.69× |
| pop32 | 575.5 | 15,435.9 | 15,405.1 | 26.82× | 26.77× |
| pop64 | 556.9 | 10,096.1 | 10,029.0 | 18.13× | 18.01× |

### 100,000 entries

| Operation | mo:fast | RSX retained | RSX stable | Retained / fast | Stable / fast |
|---|---:|---:|---:|---:|---:|
| build | 625.8 | 6,325.4 | 6,324.2 | 10.11× | 10.11× |
| push-single | 3,609.0 | 344,277.0 | 504,013.0 | 95.39× | 139.65× |
| push32 | 622.3 | 25,884.0 | 25,424.3 | 41.59× | 40.85× |
| push64 | 606.2 | 15,485.0 | 20,261.1 | 25.54× | 33.42× |
| pop-single | 1,720.0 | 184,301.0 | 345,192.0 | 107.15× | 200.69× |
| pop32 | 575.5 | 12,950.5 | 22,919.4 | 22.50× | 39.83× |
| pop64 | 556.9 | 8,863.8 | 13,791.6 | 15.92× | 24.77× |

## Inner loops at 100,000 entries

These intervals exclude RSX root opening/finalization, while retaining service and collection work. They are not pure algorithm counts.

| Structure / operation | mo:fast | RSX retained | RSX stable | Retained / fast |
|---|---:|---:|---:|---:|
| map / build | 29,274.2 | 160,662.7 | 163,436.5 | 5.49× |
| map / get-single | 1,123,176.0 | 677,555.0 | 522,965.0 | 0.60× |
| map / get-distinct32 | 322,658.1 | 173,853.0 | 180,973.8 | 0.54× |
| map / get-repeated64 | 20,396.4 | 29,534.9 | 31,968.8 | 1.45× |
| map / append32 | 125,837.2 | 202,994.2 | 203,077.9 | 1.61× |
| queue / build | 624.9 | 6,135.6 | 6,133.9 | 9.82× |
| queue / push-single | 3,190.0 | 247,814.0 | 407,550.0 | 77.68× |
| queue / push32 | 609.2 | 22,855.1 | 22,395.4 | 37.51× |
| queue / pop-single | 1,301.0 | 87,838.0 | 248,412.0 | 67.52× |
| queue / pop32 | 562.4 | 9,932.7 | 19,880.0 | 17.66× |

## Committed memory capacity after build

These are memory capacity bytes from canister status, not live allocations or retained useful payload.

| Structure | Entries | Implementation | Wasm bytes | Stable bytes |
|---|---:|---|---:|---:|
| map | 100 | mofast | 5,308,416 | 0 |
| map | 100 | rsx-retained | 17,891,328 | 65,536 |
| map | 100 | rsx-stable | 17,891,328 | 1,114,112 |
| map | 10,000 | mofast | 7,602,176 | 0 |
| map | 10,000 | rsx-retained | 17,891,328 | 65,536 |
| map | 10,000 | rsx-stable | 17,891,328 | 1,114,112 |
| map | 100,000 | mofast | 28,311,552 | 0 |
| map | 100,000 | rsx-retained | 24,248,320 | 65,536 |
| map | 100,000 | rsx-stable | 17,891,328 | 7,471,104 |
| queue | 100 | mofast | 5,308,416 | 0 |
| queue | 100 | rsx-retained | 17,891,328 | 65,536 |
| queue | 100 | rsx-stable | 17,891,328 | 1,114,112 |
| queue | 10,000 | mofast | 5,570,560 | 0 |
| queue | 10,000 | rsx-retained | 17,891,328 | 65,536 |
| queue | 10,000 | rsx-stable | 17,891,328 | 1,114,112 |
| queue | 100,000 | mofast | 8,257,536 | 0 |
| queue | 100,000 | rsx-retained | 18,939,904 | 65,536 |
| queue | 100,000 | rsx-stable | 17,891,328 | 2,162,688 |
