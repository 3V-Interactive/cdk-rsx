## Map endpoint body instructions per operation

The ratio is RSX divided by mo:fast. Less than one favors RSX.

### 100 entries

| Operation | mo:fast | RSX retained | RSX stable | Retained / fast | Stable / fast |
|---|---:|---:|---:|---:|---:|
| build | 3,971.5 | 76,103.0 | 83,935.3 | 19.16× | 21.13× |
| get-single | 2,200.0 | 114,426.0 | 199,066.0 | 52.01× | 90.48× |
| get-distinct32 | 2,166.2 | 15,875.0 | 21,337.9 | 7.33× | 9.85× |
| get-distinct64 | 2,388.9 | 14,321.5 | 18,516.1 | 6.00× | 7.75× |
| get-repeated64 | 1,508.0 | 14,181.2 | 18,389.6 | 9.40× | 12.19× |
| miss32 | 1,417.0 | 13,130.7 | 17,854.3 | 9.27× | 12.60× |
| append32 | 3,785.8 | 87,776.6 | 91,442.6 | 23.19× | 24.15× |
| replace32 | 2,513.2 | 77,726.4 | 82,799.5 | 30.93× | 32.95× |
| remove32 | 3,238.2 | 126,671.6 | 133,387.4 | 39.12× | 41.19× |

### 10,000 entries

| Operation | mo:fast | RSX retained | RSX stable | Retained / fast | Stable / fast |
|---|---:|---:|---:|---:|---:|
| build | 7,662.6 | 128,402.1 | 130,294.3 | 16.76× | 17.00× |
| get-single | 642,954.0 | 274,979.0 | 360,694.0 | 0.43× | 0.56× |
| get-distinct32 | 74,614.7 | 59,315.2 | 65,277.6 | 0.79× | 0.87× |
| get-distinct64 | 42,279.6 | 46,631.7 | 51,076.3 | 1.10× | 1.21× |
| get-repeated64 | 12,262.0 | 15,247.4 | 20,453.1 | 1.24× | 1.67× |
| miss32 | 47,274.5 | 34,476.7 | 40,191.7 | 0.73× | 0.85× |
| append32 | 77,403.8 | 158,094.9 | 166,316.7 | 2.04× | 2.15× |
| replace32 | 115,064.9 | 178,365.2 | 185,874.6 | 1.55× | 1.62× |
| remove32 | 135,810.2 | 269,056.6 | 279,888.8 | 1.98× | 2.06× |

### 100,000 entries

| Operation | mo:fast | RSX retained | RSX stable | Retained / fast | Stable / fast |
|---|---:|---:|---:|---:|---:|
| build | 29,280.7 | 160,695.4 | 163,469.6 | 5.49× | 5.58× |
| get-single | 1,123,595.0 | 769,959.0 | 615,709.0 | 0.69× | 0.55× |
| get-distinct32 | 322,671.2 | 176,859.7 | 183,991.6 | 0.55× | 0.57× |
| get-distinct64 | 225,165.8 | 140,728.5 | 146,606.1 | 0.62× | 0.65× |
| get-repeated64 | 20,403.0 | 30,983.7 | 33,423.1 | 1.52× | 1.64× |
| miss32 | 87,784.5 | 54,478.4 | 51,124.1 | 0.62× | 0.58× |
| append32 | 125,850.3 | 205,984.2 | 206,076.1 | 1.64× | 1.64× |
| replace32 | 393,502.5 | 364,550.0 | 372,874.0 | 0.93× | 0.95× |
| remove32 | 467,047.3 | 517,486.7 | 528,246.6 | 1.11× | 1.13× |

## Queue endpoint body instructions per operation

The ratio is RSX divided by mo:fast. Less than one favors RSX.

### 100 entries

| Operation | mo:fast | RSX retained | RSX stable | Retained / fast | Stable / fast |
|---|---:|---:|---:|---:|---:|
| build | 617.2 | 11,275.5 | 12,576.8 | 18.27× | 20.38× |
| push-single | 1,558.0 | 191,190.0 | 351,661.0 | 122.72× | 225.71× |
| push32 | 622.3 | 14,819.4 | 19,415.1 | 23.81× | 31.20× |
| push64 | 606.2 | 12,025.2 | 14,180.1 | 19.84× | 23.39× |
| pop-single | 1,720.0 | 190,768.0 | 352,601.0 | 110.91× | 205.00× |
| pop32 | 575.5 | 13,735.8 | 18,715.5 | 23.87× | 32.52× |
| pop64 | 556.9 | 10,857.3 | 13,302.7 | 19.50× | 23.89× |

### 10,000 entries

| Operation | mo:fast | RSX retained | RSX stable | Retained / fast | Stable / fast |
|---|---:|---:|---:|---:|---:|
| build | 624.3 | 11,863.9 | 11,762.4 | 19.00× | 18.84× |
| push-single | 1,558.0 | 460,546.0 | 535,188.0 | 295.60× | 343.51× |
| push32 | 622.3 | 22,961.4 | 25,051.2 | 36.90× | 40.25× |
| push64 | 606.2 | 16,336.4 | 17,237.0 | 26.95× | 28.43× |
| pop-single | 1,720.0 | 190,738.0 | 352,884.0 | 110.89× | 205.17× |
| pop32 | 575.5 | 16,512.7 | 18,975.7 | 28.69× | 32.97× |
| pop64 | 556.9 | 12,386.0 | 13,573.1 | 22.24× | 24.37× |

### 100,000 entries

| Operation | mo:fast | RSX retained | RSX stable | Retained / fast | Stable / fast |
|---|---:|---:|---:|---:|---:|
| build | 625.8 | 12,527.4 | 12,471.4 | 20.02× | 19.93× |
| push-single | 3,609.0 | 432,509.0 | 512,412.0 | 119.84× | 141.98× |
| push32 | 622.3 | 32,747.5 | 34,945.9 | 52.62× | 56.15× |
| push64 | 606.2 | 21,389.5 | 22,478.9 | 35.28× | 37.08× |
| pop-single | 1,720.0 | 190,738.0 | 352,884.0 | 110.89× | 205.17× |
| pop32 | 575.5 | 24,178.7 | 26,633.2 | 42.01× | 46.28× |
| pop64 | 556.9 | 16,260.4 | 17,441.9 | 29.20× | 31.32× |

## Inner loops at 100,000 entries

These intervals exclude RSX root opening/finalization, while retaining service and collection work. They are not pure algorithm counts.

| Structure / operation | mo:fast | RSX retained | RSX stable | Retained / fast |
|---|---:|---:|---:|---:|
| map / build | 29,274.2 | 160,589.1 | 163,362.9 | 5.49× |
| map / get-single | 1,123,176.0 | 677,051.0 | 522,461.0 | 0.60× |
| map / get-distinct32 | 322,658.1 | 173,842.1 | 180,962.8 | 0.54× |
| map / get-repeated64 | 20,396.4 | 29,531.9 | 31,965.8 | 1.45× |
| map / append32 | 125,837.2 | 202,921.5 | 203,005.2 | 1.61× |
| queue / build | 624.9 | 12,334.3 | 12,277.9 | 19.74× |
| queue / push-single | 3,190.0 | 335,331.0 | 415,234.0 | 105.12× |
| queue / push32 | 609.2 | 29,707.6 | 31,906.1 | 48.76× |
| queue / pop-single | 1,301.0 | 93,924.0 | 255,370.0 | 72.19× |
| queue / pop32 | 562.4 | 21,149.5 | 23,586.1 | 37.61× |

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
| queue | 100,000 | rsx-retained | 21,102,592 | 65,536 |
| queue | 100,000 | rsx-stable | 17,891,328 | 4,259,840 |
