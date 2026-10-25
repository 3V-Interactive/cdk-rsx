# Sketch owner measurements

Only the new sketch owner is populated. Each timing row is 32 fresh updates. No no-op or page-fee subtraction.

| Row | Endpoint mean | Min | Max | Body Counter0 mean | Heap fees mean | Access/dirty regions mean | Exact probes | Observed false positives |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| count-min-1-0miss-scalar-only | 738275.9375 | 738210 | 738280 | 167671 | 720000 | 5/4 | 0 | — |
| count-min-1-50miss-scalar-only | 738271.5625 | 738180 | 738280 | 167671 | 720000 | 5/4 | 0 | — |
| count-min-1-99miss-scalar-only | 738273.75 | 738180 | 738280 | 167671 | 720000 | 5/4 | 0 | — |
| count-min-100-0miss-scalar-only | 1042542.75 | 1042479 | 1042549 | 471385 | 720000 | 5/4 | 0 | — |
| count-min-100-50miss-scalar-only | 1042536.1875 | 1042479 | 1042549 | 471385 | 720000 | 5/4 | 0 | — |
| count-min-100-99miss-scalar-only | 1042505.5625 | 1042449 | 1042549 | 471385 | 720000 | 5/4 | 0 | — |
| counting-1-0miss-scalar-only | 738347.125 | 738319 | 738349 | 167810 | 720000 | 5/4 | 0 | 0 |
| counting-1-0miss-scalar-plus-exact | 743405.40625 | 743173 | 743497 | 172866.28125 | 720000 | 5/4 | 32 | 0 |
| counting-1-0miss-batch-only | 740206.125 | 740178 | 740208 | 169667 | 720000 | 5/4 | 0 | 0 |
| counting-1-0miss-batch-plus-exact | 745264.40625 | 745032 | 745356 | 174723.28125 | 720000 | 5/4 | 32 | 0 |
| counting-1-50miss-scalar-only | 738272.4375 | 738128 | 738349 | 167735.3125 | 720000 | 5/4 | 0 | 1 |
| counting-1-50miss-scalar-plus-exact | 741126 | 738130 | 748459 | 170586.875 | 720000 | 5/4 | 17 | 1 |
| counting-1-50miss-batch-only | 740131.4375 | 739987 | 740208 | 169592.3125 | 720000 | 5/4 | 0 | 1 |
| counting-1-50miss-batch-plus-exact | 742985 | 739989 | 750318 | 172443.875 | 720000 | 5/4 | 17 | 1 |
| counting-1-99miss-scalar-only | 738196.46875 | 738128 | 738349 | 167659.34375 | 720000 | 5/4 | 0 | 1 |
| counting-1-99miss-scalar-plus-exact | 738514.34375 | 738130 | 748459 | 167975.21875 | 720000 | 5/4 | 1 | 1 |
| counting-1-99miss-batch-only | 740055.46875 | 739987 | 740208 | 169516.34375 | 720000 | 5/4 | 0 | 1 |
| counting-1-99miss-batch-plus-exact | 740373.34375 | 739989 | 750318 | 169832.21875 | 720000 | 5/4 | 1 | 1 |
| counting-100-0miss-scalar-only | 1490016.125 | 1220018 | 1860018 | 918924 | 720000 | 5/4 | 0 | 0 |
| counting-100-0miss-scalar-plus-exact | 2787904.65625 | 2368680 | 3327553 | 2216753.65625 | 720000 | 5/4 | 3200 | 0 |
| counting-100-0miss-batch-only | 943226.75 | 935643 | 948198 | 372132.625 | 720000 | 5/4 | 0 | 0 |
| counting-100-0miss-batch-plus-exact | 2241058.40625 | 2008754 | 2415906 | 1669962.28125 | 720000 | 5/4 | 3200 | 0 |
| counting-100-50miss-scalar-only | 1501982.21875 | 1132359 | 1772059 | 930890.09375 | 720000 | 5/4 | 0 | 15 |
| counting-100-50miss-scalar-plus-exact | 2115675.15625 | 1785864 | 2426460 | 1544581.03125 | 720000 | 5/4 | 1615 | 15 |
| counting-100-50miss-batch-only | 936408.25 | 929979 | 943143 | 365314.125 | 720000 | 5/4 | 0 | 15 |
| counting-100-50miss-batch-plus-exact | 1550101.1875 | 1354769 | 1753911 | 979005.0625 | 720000 | 5/4 | 1615 | 15 |
| counting-100-99miss-scalar-only | 1496488.03125 | 1283414 | 1763559 | 925450.59375 | 720000 | 5/4 | 0 | 29 |
| counting-100-99miss-scalar-plus-exact | 1510700.1875 | 1288544 | 1768485 | 939676.0625 | 720000 | 5/4 | 61 | 29 |
| counting-100-99miss-batch-only | 928644.65625 | 924798 | 934407 | 357605.21875 | 720000 | 5/4 | 0 | 29 |
| counting-100-99miss-batch-plus-exact | 942856.8125 | 929843 | 974977 | 371830.6875 | 720000 | 5/4 | 61 | 29 |
| cuckoo-1-0miss-scalar-only | 737929.125 | 737814 | 739672 | 167392 | 720000 | 5/4 | 0 | 0 |
| cuckoo-1-0miss-scalar-plus-exact | 742987.40625 | 742690 | 744808 | 172448.28125 | 720000 | 5/4 | 32 | 0 |
| cuckoo-1-50miss-scalar-only | 738121 | 737819 | 738387 | 167583.875 | 720000 | 5/4 | 0 | 0 |
| cuckoo-1-50miss-scalar-plus-exact | 740658.6875 | 738359 | 743022 | 170119.5625 | 720000 | 5/4 | 16 | 0 |
| cuckoo-1-99miss-scalar-only | 738385.125 | 738357 | 738387 | 167848 | 720000 | 5/4 | 0 | 0 |
| cuckoo-1-99miss-scalar-plus-exact | 738387.125 | 738359 | 738389 | 167848 | 720000 | 5/4 | 0 | 0 |
| cuckoo-100-0miss-scalar-only | 1180871.0625 | 1173948 | 1186453 | 609778.9375 | 720000 | 5/4 | 0 | 0 |
| cuckoo-100-0miss-scalar-plus-exact | 2478702.71875 | 2249827 | 2651865 | 1907608.59375 | 720000 | 5/4 | 3200 | 0 |
| cuckoo-100-50miss-scalar-only | 1203463.15625 | 1198842 | 1211265 | 632371.03125 | 720000 | 5/4 | 0 | 0 |
| cuckoo-100-50miss-scalar-plus-exact | 1802424.1875 | 1620497 | 2015968 | 1231330.0625 | 720000 | 5/4 | 1600 | 0 |
| cuckoo-100-99miss-scalar-only | 1224684.40625 | 1223197 | 1229806 | 653662.28125 | 720000 | 5/4 | 0 | 0 |
| cuckoo-100-99miss-scalar-plus-exact | 1229772.6875 | 1228239 | 1234942 | 658748.5625 | 720000 | 5/4 | 32 | 0 |
| binary-fuse-1-0miss-scalar-only | 738691.125 | 738663 | 738693 | 168154 | 720000 | 5/4 | 0 | 0 |
| binary-fuse-1-0miss-scalar-plus-exact | 743749.40625 | 743517 | 743841 | 173210.28125 | 720000 | 5/4 | 32 | 0 |
| binary-fuse-1-0miss-batch-only | 742119.125 | 742091 | 742121 | 171580 | 720000 | 5/4 | 0 | 0 |
| binary-fuse-1-0miss-batch-plus-exact | 747177.40625 | 746945 | 747269 | 176636.28125 | 720000 | 5/4 | 32 | 0 |
| binary-fuse-1-50miss-scalar-only | 738683.125 | 738647 | 738693 | 168146 | 720000 | 5/4 | 0 | 0 |
| binary-fuse-1-50miss-scalar-plus-exact | 741220.8125 | 738649 | 743841 | 170681.6875 | 720000 | 5/4 | 16 | 0 |
| binary-fuse-1-50miss-batch-only | 742111.125 | 742075 | 742121 | 171572 | 720000 | 5/4 | 0 | 0 |
| binary-fuse-1-50miss-batch-plus-exact | 744648.8125 | 742077 | 747269 | 174107.6875 | 720000 | 5/4 | 16 | 0 |
| binary-fuse-1-99miss-scalar-only | 738675.125 | 738647 | 738677 | 168138 | 720000 | 5/4 | 0 | 0 |
| binary-fuse-1-99miss-scalar-plus-exact | 738677.125 | 738649 | 738679 | 168138 | 720000 | 5/4 | 0 | 0 |
| binary-fuse-1-99miss-batch-only | 742103.125 | 742075 | 742105 | 171564 | 720000 | 5/4 | 0 | 0 |
| binary-fuse-1-99miss-batch-plus-exact | 742105.125 | 742077 | 742107 | 171564 | 720000 | 5/4 | 0 | 0 |
| binary-fuse-100-0miss-scalar-only | 1254416.125 | 1254388 | 1254418 | 683324 | 720000 | 5/4 | 0 | 0 |
| binary-fuse-100-0miss-scalar-plus-exact | 2552256.53125 | 2321859 | 2722262 | 1981153.65625 | 720000 | 5/4 | 3200 | 0 |
| binary-fuse-100-0miss-batch-only | 1078314.15625 | 1066906 | 1091033 | 507220.03125 | 720000 | 5/4 | 0 | 0 |
| binary-fuse-100-0miss-batch-plus-exact | 2376145.8125 | 2147071 | 2551065 | 1805049.6875 | 720000 | 5/4 | 3200 | 0 |
| binary-fuse-100-50miss-scalar-only | 1253616.125 | 1253588 | 1253618 | 682524 | 720000 | 5/4 | 0 | 0 |
| binary-fuse-100-50miss-scalar-plus-exact | 1852577.15625 | 1668085 | 2067860 | 1281483.03125 | 720000 | 5/4 | 1600 | 0 |
| binary-fuse-100-50miss-batch-only | 1078266.25 | 1067621 | 1091316 | 507172.125 | 720000 | 5/4 | 0 | 0 |
| binary-fuse-100-50miss-batch-plus-exact | 1677227.28125 | 1495167 | 1895340 | 1106131.15625 | 720000 | 5/4 | 1600 | 0 |
| binary-fuse-100-99miss-scalar-only | 1252762.125 | 1252734 | 1252764 | 681740 | 720000 | 5/4 | 0 | 0 |
| binary-fuse-100-99miss-scalar-plus-exact | 1257850.40625 | 1257660 | 1257912 | 686826.28125 | 720000 | 5/4 | 32 | 0 |
| binary-fuse-100-99miss-batch-only | 1076581.53125 | 1063892 | 1093679 | 505557.40625 | 720000 | 5/4 | 0 | 0 |
| binary-fuse-100-99miss-batch-plus-exact | 1081669.8125 | 1069022 | 1098821 | 510643.6875 | 720000 | 5/4 | 32 | 0 |
| bloom-128k-1-0miss-scalar-only | 737652.125 | 737624 | 737654 | 167115 | 720000 | 5/4 | 0 | 0 |
| bloom-128k-1-0miss-scalar-plus-exact | 742710.40625 | 742478 | 742802 | 172171.28125 | 720000 | 5/4 | 32 | 0 |
| bloom-128k-1-0miss-batch-only | 740120.125 | 740092 | 740122 | 169581 | 720000 | 5/4 | 0 | 0 |
| bloom-128k-1-0miss-batch-plus-exact | 745178.40625 | 744946 | 745270 | 174637.28125 | 720000 | 5/4 | 32 | 0 |
| bloom-128k-1-50miss-scalar-only | 737594.5 | 737477 | 737654 | 167057.375 | 720000 | 5/4 | 0 | 1 |
| bloom-128k-1-50miss-scalar-plus-exact | 740448.0625 | 737479 | 747764 | 169908.9375 | 720000 | 5/4 | 17 | 1 |
| bloom-128k-1-50miss-batch-only | 740062.5 | 739945 | 740122 | 169523.375 | 720000 | 5/4 | 0 | 1 |
| bloom-128k-1-50miss-batch-plus-exact | 742916.0625 | 739947 | 750232 | 172374.9375 | 720000 | 5/4 | 17 | 1 |
| bloom-128k-1-99miss-scalar-only | 737535.84375 | 737477 | 737654 | 166998.71875 | 720000 | 5/4 | 0 | 1 |
| bloom-128k-1-99miss-scalar-plus-exact | 737853.71875 | 737479 | 747764 | 167314.59375 | 720000 | 5/4 | 1 | 1 |
| bloom-128k-1-99miss-batch-only | 740003.84375 | 739945 | 740122 | 169464.71875 | 720000 | 5/4 | 0 | 1 |
| bloom-128k-1-99miss-batch-plus-exact | 740321.71875 | 739947 | 750232 | 169780.59375 | 720000 | 5/4 | 1 | 1 |
| bloom-128k-100-0miss-scalar-only | 990516.125 | 990488 | 990518 | 419424 | 720000 | 5/4 | 0 | 0 |
| bloom-128k-100-0miss-scalar-plus-exact | 2288347.78125 | 2057959 | 2458292 | 1717253.65625 | 720000 | 5/4 | 3200 | 0 |
| bloom-128k-100-0miss-batch-only | 930800.0625 | 923523 | 941515 | 359705.9375 | 720000 | 5/4 | 0 | 0 |
| bloom-128k-100-0miss-batch-plus-exact | 2228631.71875 | 1991886 | 2408519 | 1657535.59375 | 720000 | 5/4 | 3200 | 0 |
| bloom-128k-100-50miss-scalar-only | 984318.28125 | 983961 | 984811 | 413226.15625 | 720000 | 5/4 | 0 | 15 |
| bloom-128k-100-50miss-scalar-plus-exact | 1598011.21875 | 1398699 | 1798740 | 1026917.09375 | 720000 | 5/4 | 1615 | 15 |
| bloom-128k-100-50miss-batch-only | 924934.53125 | 915281 | 937455 | 353840.40625 | 720000 | 5/4 | 0 | 15 |
| bloom-128k-100-50miss-batch-plus-exact | 1538627.46875 | 1343561 | 1738645 | 967531.34375 | 720000 | 5/4 | 1615 | 15 |
| bloom-128k-100-99miss-scalar-only | 978139.34375 | 977505 | 979224 | 407101.90625 | 720000 | 5/4 | 0 | 29 |
| bloom-128k-100-99miss-scalar-plus-exact | 992351.5 | 982729 | 1023858 | 421327.375 | 720000 | 5/4 | 61 | 29 |
| bloom-128k-100-99miss-batch-only | 918280.8125 | 906889 | 933872 | 347241.375 | 720000 | 5/4 | 0 | 29 |
| bloom-128k-100-99miss-batch-plus-exact | 932492.96875 | 915926 | 969054 | 361466.84375 | 720000 | 5/4 | 61 | 29 |
| bloom-512k-1-0miss-scalar-only | 737652.125 | 737624 | 737654 | 167115 | 720000 | 5/4 | 0 | 0 |
| bloom-512k-1-0miss-scalar-plus-exact | 742710.40625 | 742478 | 742802 | 172171.28125 | 720000 | 5/4 | 32 | 0 |
| bloom-512k-1-0miss-batch-only | 740122.125 | 740094 | 740124 | 169583 | 720000 | 5/4 | 0 | 0 |
| bloom-512k-1-0miss-batch-plus-exact | 745180.40625 | 744948 | 745272 | 174639.28125 | 720000 | 5/4 | 32 | 0 |
| bloom-512k-1-50miss-scalar-only | 737580.40625 | 737477 | 737654 | 167043.28125 | 720000 | 5/4 | 0 | 0 |
| bloom-512k-1-50miss-scalar-plus-exact | 740118.09375 | 737479 | 742802 | 169578.96875 | 720000 | 5/4 | 16 | 0 |
| bloom-512k-1-50miss-batch-only | 740050.40625 | 739947 | 740124 | 169511.28125 | 720000 | 5/4 | 0 | 0 |
| bloom-512k-1-50miss-batch-plus-exact | 742588.09375 | 739949 | 745272 | 172046.96875 | 720000 | 5/4 | 16 | 0 |
| bloom-512k-1-99miss-scalar-only | 737511.0625 | 737477 | 737564 | 166973.9375 | 720000 | 5/4 | 0 | 0 |
| bloom-512k-1-99miss-scalar-plus-exact | 737513.0625 | 737479 | 737566 | 166973.9375 | 720000 | 5/4 | 0 | 0 |
| bloom-512k-1-99miss-batch-only | 739981.0625 | 739947 | 740034 | 169441.9375 | 720000 | 5/4 | 0 | 0 |
| bloom-512k-1-99miss-batch-plus-exact | 739983.0625 | 739949 | 740036 | 169441.9375 | 720000 | 5/4 | 0 | 0 |
| bloom-512k-100-0miss-scalar-only | 1450516.125 | 1390488 | 1470518 | 879424 | 720000 | 5/4 | 0 | 0 |
| bloom-512k-100-0miss-scalar-plus-exact | 2748406.84375 | 2537959 | 2938362 | 2177253.65625 | 720000 | 5/4 | 3200 | 0 |
| bloom-512k-100-0miss-batch-only | 931247.59375 | 916447 | 940364 | 360153.46875 | 720000 | 5/4 | 0 | 0 |
| bloom-512k-100-0miss-batch-plus-exact | 2229079.25 | 1998268 | 2405495 | 1657983.125 | 720000 | 5/4 | 3200 | 0 |
| bloom-512k-100-50miss-scalar-only | 1445863.84375 | 1383263 | 1463510 | 874771.71875 | 720000 | 5/4 | 0 | 0 |
| bloom-512k-100-50miss-scalar-plus-exact | 2044824.875 | 1876962 | 2277524 | 1473730.75 | 720000 | 5/4 | 1600 | 0 |
| bloom-512k-100-50miss-batch-only | 923557.6875 | 911559 | 935545 | 352463.5625 | 720000 | 5/4 | 0 | 0 |
| bloom-512k-100-50miss-batch-plus-exact | 1522518.71875 | 1335673 | 1731931 | 951422.59375 | 720000 | 5/4 | 1600 | 0 |
| bloom-512k-100-99miss-scalar-only | 1443794.5 | 1376218 | 1456522 | 872772.375 | 720000 | 5/4 | 0 | 0 |
| bloom-512k-100-99miss-scalar-plus-exact | 1448882.78125 | 1381246 | 1461607 | 877858.65625 | 720000 | 5/4 | 32 | 0 |
| bloom-512k-100-99miss-batch-only | 917038.65625 | 905267 | 929168 | 346014.53125 | 720000 | 5/4 | 0 | 0 |
| bloom-512k-100-99miss-batch-plus-exact | 922126.9375 | 910295 | 934298 | 351100.8125 | 720000 | 5/4 | 32 | 0 |
| exact-set-1-0miss-scalar-only | 741902.40625 | 741670 | 741994 | 171365.28125 | 720000 | 5/4 | 32 | — |
| exact-set-1-50miss-scalar-only | 744431.84375 | 741760 | 746979 | 173894.71875 | 720000 | 5/4 | 32 | — |
| exact-set-1-99miss-scalar-only | 746939.8125 | 746868 | 746979 | 176402.6875 | 720000 | 5/4 | 32 | — |
| exact-set-100-0miss-scalar-only | 2047547.78125 | 1817159 | 2217492 | 1476455.65625 | 720000 | 5/4 | 3200 | — |
| exact-set-100-50miss-scalar-only | 2545918.78125 | 2467534 | 2629004 | 1974826.65625 | 720000 | 5/4 | 3200 | — |
| exact-set-100-99miss-scalar-only | 2861661.28125 | 2793893 | 2874667 | 2290569.15625 | 720000 | 5/4 | 3200 | — |
| count-min-add-1-scalar | 899352 | 899352 | 899352 | 329815 | 720000 | 5/4 | 0 | — |
| count-min-add-1000-scalar | 4801729 | 4801729 | 4801729 | 4231953 | 720000 | 5/4 | 0 | — |
| count-min-add-32-default | 1101193 | 1101193 | 1101193 | 531654 | 720000 | 5/4 | 0 | — |
| count-min-add-32-sparse | 1100992 | 1100992 | 1100992 | 531453 | 720000 | 5/4 | 0 | — |
| count-min-add-32-dense | 1586182 | 1586182 | 1586182 | 1016643 | 1040000 | 7/6 | 0 | — |
| count-min-add-128-default | 1568702 | 1568702 | 1568702 | 998994 | 720000 | 5/4 | 0 | — |
| count-min-add-128-sparse | 1568501 | 1568501 | 1568501 | 998793 | 720000 | 5/4 | 0 | — |
| count-min-add-128-dense | 1656062 | 1656062 | 1656062 | 1086354 | 1040000 | 7/6 | 0 | — |
| count-min-add-256-default | 1749517 | 1749517 | 1749517 | 1179809 | 1040000 | 7/6 | 0 | — |
| count-min-add-256-sparse | 2150904 | 2150904 | 2150904 | 1581196 | 720000 | 5/4 | 0 | — |
| count-min-add-256-dense | 1749324 | 1749324 | 1749324 | 1179616 | 1040000 | 7/6 | 0 | — |
| count-min-add-512-default | 1936074 | 1936074 | 1936074 | 1366366 | 1040000 | 7/6 | 0 | — |
| count-min-add-512-sparse | 3569050 | 3569050 | 3569050 | 2999272 | 1040000 | 7/6 | 0 | — |
| count-min-add-512-dense | 1935881 | 1935881 | 1935881 | 1366173 | 1040000 | 7/6 | 0 | — |
| count-min-add-1000-default | 2291710 | 2291710 | 2291710 | 1722002 | 1040000 | 7/6 | 0 | — |
| count-min-add-1000-sparse | 5381638 | 5381638 | 5381638 | 4811860 | 1040000 | 7/6 | 0 | — |
| count-min-add-1000-dense | 2291517 | 2291517 | 2291517 | 1721809 | 1040000 | 7/6 | 0 | — |
| count-min-merge | 2201783 | 2201783 | 2201783 | 1632246 | 1040000 | 7/6 | 0 | — |
| counting-insert-1-scalar | 898347 | 898347 | 898347 | 328675 | 720000 | 5/4 | 0 | — |
| counting-remove-1-scalar | 898340 | 898340 | 898340 | 328668 | 720000 | 5/4 | 0 | — |
| counting-insert-1-batch | 904261.6875 | 903811 | 904321 | 334587.6875 | 720000 | 5/4 | 0 | — |
| counting-remove-1-batch | 904260.6875 | 903810 | 904320 | 334586.6875 | 720000 | 5/4 | 0 | — |
| counting-insert-32-scalar | 4090240 | 3540240 | 4660240 | 3520428 | 720000 | 5/4 | 0 | — |
| counting-remove-32-scalar | 4089861 | 3539861 | 4659861 | 3520049 | 720000 | 5/4 | 0 | — |
| counting-insert-32-batch | 4293859.90625 | 3744350 | 4866522 | 3724045.90625 | 720000 | 5/4 | 0 | — |
| counting-remove-32-batch | 4293492.03125 | 3743989 | 4866153 | 3723678.03125 | 720000 | 5/4 | 0 | — |
| cuckoo-insert-1-scalar | 927187.84375 | 897068 | 1152566 | 357515.84375 | 720000 | 5/4 | 0 | — |
| cuckoo-remove-1-scalar | 897337.375 | 897113 | 897690 | 327665.375 | 720000 | 5/4 | 0 | — |
| cuckoo-insert-32-scalar | 1501146.96875 | 1427269 | 1554257 | 931404.96875 | 720000 | 5/4 | 0 | — |
| cuckoo-remove-32-scalar | 1427455.5625 | 1424626 | 1432089 | 857713.5625 | 720000 | 5/4 | 0 | — |

Count-Min estimates are approximate frequencies and may overcount collisions. The host constructs the complete expected 4×2048 matrix and checks each returned estimate/sum against it; count-1 rows check individual estimates. This checks more than non-underestimation without claiming that the IC runner exports every saved counter.

False positives are empirical on these exact request series. Filters have different memory budgets; matching nominal or observed false-positive rates is not claimed. Each known member is asserted in the guest before aggregate results are returned. Filter-only positives are checked for repeat/scalar/batch stability; filter-plus-exact outputs match the exact key oracle.

Mutation setup, cleanup and frequency reset are outside captures. Counting/Cuckoo deletion is authorized by the exact admitted ID interval, never by a positive filter result. Restoration returns that interval and Count-Min matrix to baseline; Cuckoo placement may change, but balanced insertion/removal restores its fingerprint-pair multiset and membership answers. The fixed-input baseline snapshot must match after all cleanup.

Reserved-block status and IC memory inspection are separate from live-entry bytes, retained heap metadata and stable physical high-water. Profiles are separate captures of at most eight keys, with same-input companions; observer instruction deltas must be zero. Raw traces and completeness receipts remain authoritative.

Lifecycle: same-wasm-keep-and-legitimate-overflow-full-edges: PASS; bad-contract-upgrade-rollback: PASS; add-merge-counting-cuckoo-trap-rollback: PASS; committed-sketch-updates-keep-and-admitted-baseline-restore: PASS.

Independent native fixtures cover full matrices, hash/reference vectors and collision/overflow/full cases. This IC runner samples exact aggregate/point estimates, complete endpoints, admitted mutation intervals, trap rollback and KEEP; it does not enumerate every stable byte or prove a statistical guarantee.
