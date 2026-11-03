# Ashroot structural overhead measurements

API/direct comparisons preserve integrity. Prepared component samples are separate; never sum their isolated instruction measurements to predict composed cost. Whole instructions include page charges; instructionsExcludingPages subtracts that same finished trace's included page charge and retains other execution/system charges. Do not subtract whole-call pages from API/frame counter intervals. Local host times are diagnostic. Memory is capacity/accounting, not live/peak/RSS.

Status: **PASS**. Native counters: ATTACHED.

## baseline

Coverage: PASS; 0 unrun/failed cells.

| Case | API | Engine | N | Best direct layout | Direct executed instructions | Ashroot executed instructions | Delta |
| --- | --- | --- | ---: | --- | ---: | ---: | ---: |
| atomic-explicit-trap | Database.atomic | hylix | 32 | flat | 983,897 | 1,074,096 | +90,199 |
| atomic-explicit-trap | Database.atomic | minima | 32 | reference | 1,105,483 | 1,040,317 | -65,166 |
| atomic-explicit-trap | Database.atomic | nyxus | 32 | reference | 865,054 | 879,592 | +14,538 |
| atomic-factory-trap | Database.atomic | hylix | 32 | reference | 908,690 | 1,004,669 | +95,979 |
| atomic-factory-trap | Database.atomic | minima | 32 | reference | 1,094,553 | 1,028,756 | -65,797 |
| atomic-factory-trap | Database.atomic | nyxus | 32 | reference | 855,206 | 869,007 | +13,801 |
| atomic-late-refusal | Database.atomic | hylix | 32 | flat | 928,877 | 1,010,569 | +81,692 |
| atomic-late-refusal | Database.atomic | minima | 32 | reference | 1,018,922 | 1,031,427 | +12,505 |
| atomic-late-refusal | Database.atomic | nyxus | 32 | reference | 859,124 | 870,395 | +11,271 |
| atomic-success | Database.atomic | hylix | 32 | reference | 1,060,605 | 1,146,488 | +85,883 |
| atomic-success | Database.atomic | minima | 32 | reference | 1,019,188 | 1,021,416 | +2,228 |
| atomic-success | Database.atomic | nyxus | 32 | reference | 858,974 | 861,210 | +2,236 |
| bind-full-world | Database.bind | hylix | 32 | flat | 342,485 | 2,179,544 | +1,837,059 |
| bind-full-world | Database.bind | minima | 32 | flat | 502,224 | 15,994,572 | +15,492,348 |
| bind-full-world | Database.bind | nyxus | 32 | flat | 261,782 | 11,713,469 | +11,451,687 |
| clear-all | Database.clear_all | hylix | 32 | flat | 1,093,715 | 1,186,273 | +92,558 |
| clear-all | Database.clear_all | hylix | 1024 | flat | 9,243,920 | 9,643,871 | +399,951 |
| clear-all | Database.clear_all | minima | 32 | flat | 962,279 | 895,535 | -66,744 |
| clear-all | Database.clear_all | minima | 1024 | flat | 2,260,272 | 2,193,306 | -66,966 |
| clear-all | Database.clear_all | nyxus | 32 | reference | 767,766 | 766,870 | -896 |
| clear-all | Database.clear_all | nyxus | 1024 | reference | 2,411,876 | 2,410,980 | -896 |
| clear-all-bound-bytes | Database.clear_all | hylix | 32 | flat | 691,870 | 750,803 | +58,933 |
| clear-all-bound-bytes | Database.clear_all | minima | 32 | reference | 505,201 | 424,869 | -80,332 |
| clear-all-bound-bytes | Database.clear_all | nyxus | 32 | reference | 425,399 | 425,043 | -356 |
| clear-all-bound-rows | Database.clear_all | hylix | 32 | flat | 691,929 | 750,862 | +58,933 |
| clear-all-bound-rows | Database.clear_all | minima | 32 | reference | 505,260 | 424,928 | -80,332 |
| clear-all-bound-rows | Database.clear_all | nyxus | 32 | reference | 425,458 | 425,102 | -356 |
| clear-all-empty | Database.clear_all | hylix | 32 | flat | 1,139,873 | 1,312,477 | +172,604 |
| clear-all-empty | Database.clear_all | minima | 32 | reference | 625,314 | 558,195 | -67,119 |
| clear-all-empty | Database.clear_all | nyxus | 32 | reference | 429,711 | 428,815 | -896 |
| clear-all-zero-bytes | Database.clear_all | hylix | 32 | reference | 342,340 | 502,591 | +160,251 |
| clear-all-zero-bytes | Database.clear_all | minima | 32 | reference | 261,643 | 421,883 | +160,240 |
| clear-all-zero-bytes | Database.clear_all | nyxus | 32 | reference | 261,637 | 421,888 | +160,251 |
| clear-all-zero-rows | Database.clear_all | hylix | 32 | reference | 342,402 | 502,652 | +160,250 |
| clear-all-zero-rows | Database.clear_all | minima | 32 | reference | 261,705 | 421,944 | +160,239 |
| clear-all-zero-rows | Database.clear_all | nyxus | 32 | reference | 261,699 | 421,949 | +160,250 |
| clear-table | Database.clear_table | hylix | 32 | reference | 965,229 | 2,382,855 | +1,417,626 |
| clear-table | Database.clear_table | hylix | 1024 | flat | 9,142,110 | 123,174,475 | +114,032,365 |
| clear-table | Database.clear_table | minima | 32 | flat | 841,517 | 1,368,596 | +527,079 |
| clear-table | Database.clear_table | minima | 1024 | flat | 2,139,510 | 18,933,090 | +16,793,580 |
| clear-table | Database.clear_table | nyxus | 32 | flat | 760,330 | 1,147,146 | +386,816 |
| clear-table | Database.clear_table | nyxus | 1024 | flat | 2,403,459 | 16,796,674 | +14,393,215 |
| clear-table-bound-bytes | Database.clear_table | hylix | 32 | reference | 830,331 | 588,453 | -241,878 |
| clear-table-bound-bytes | Database.clear_table | minima | 32 | reference | 421,943 | 422,193 | +250 |
| clear-table-bound-bytes | Database.clear_table | nyxus | 32 | reference | 421,935 | 422,160 | +225 |
| clear-table-bound-rows | Database.clear_table | hylix | 32 | reference | 830,390 | 588,519 | -241,871 |
| clear-table-bound-rows | Database.clear_table | minima | 32 | reference | 422,002 | 422,259 | +257 |
| clear-table-bound-rows | Database.clear_table | nyxus | 32 | reference | 421,994 | 422,226 | +232 |
| clear-table-empty | Database.clear_table | hylix | 32 | reference | 1,095,401 | 939,542 | -155,859 |
| clear-table-empty | Database.clear_table | minima | 32 | reference | 422,357 | 427,571 | +5,214 |
| clear-table-empty | Database.clear_table | nyxus | 32 | reference | 422,351 | 429,065 | +6,714 |
| clear-table-zero-bytes | Database.clear_table | hylix | 32 | reference | 342,408 | 588,453 | +246,045 |
| clear-table-zero-bytes | Database.clear_table | minima | 32 | reference | 261,713 | 422,193 | +160,480 |
| clear-table-zero-bytes | Database.clear_table | nyxus | 32 | reference | 261,705 | 422,160 | +160,455 |
| clear-table-zero-edges | Database.clear_table | hylix | 32 | reference | 342,435 | 642,000 | +299,565 |
| clear-table-zero-edges | Database.clear_table | minima | 32 | reference | 261,740 | 506,597 | +244,857 |
| clear-table-zero-edges | Database.clear_table | nyxus | 32 | reference | 261,732 | 506,451 | +244,719 |
| clear-table-zero-rows | Database.clear_table | hylix | 32 | reference | 342,460 | 588,519 | +246,059 |
| clear-table-zero-rows | Database.clear_table | minima | 32 | reference | 261,765 | 422,259 | +160,494 |
| clear-table-zero-rows | Database.clear_table | nyxus | 32 | reference | 261,757 | 422,226 | +160,469 |
| composite-range | IndexView.entries, Composite | hylix | 32 | reference | 609,963 | 614,934 | +4,971 |
| composite-range | IndexView.entries, Composite | minima | 32 | reference | 427,169 | 429,361 | +2,192 |
| composite-range | IndexView.entries, Composite | nyxus | 32 | reference | 426,530 | 429,359 | +2,829 |
| create-attach-bind | Database.create | hylix | 32 | flat | 1,272,542 | 7,482,311 | +6,209,769 |
| create-attach-bind | Database.create | minima | 32 | flat | 966,924 | 48,797,614 | +47,830,690 |
| create-attach-bind | Database.create | nyxus | 32 | flat | 831,509 | 35,549,040 | +34,717,531 |
| custom-query | TableRead.query, Definition.query | hylix | 32 | reference | 586,536 | 586,164 | -372 |
| custom-query | TableRead.query, Definition.query | minima | 32 | reference | 422,522 | 422,146 | -376 |
| custom-query | TableRead.query, Definition.query | nyxus | 32 | reference | 422,529 | 422,154 | -375 |
| db-contains-hit | Database.contains_key | hylix | 32 | reference | 590,601 | 590,764 | +163 |
| db-contains-hit | Database.contains_key | hylix | 1024 | reference | 674,024 | 674,189 | +165 |
| db-contains-hit | Database.contains_key | minima | 32 | reference | 503,187 | 503,257 | +70 |
| db-contains-hit | Database.contains_key | minima | 1024 | reference | 583,303 | 583,373 | +70 |
| db-contains-hit | Database.contains_key | nyxus | 32 | reference | 422,658 | 422,801 | +143 |
| db-contains-hit | Database.contains_key | nyxus | 1024 | reference | 502,776 | 502,913 | +137 |
| db-contains-miss | Database.contains_key | hylix | 32 | reference | 590,687 | 590,850 | +163 |
| db-contains-miss | Database.contains_key | minima | 32 | reference | 423,255 | 423,408 | +153 |
| db-contains-miss | Database.contains_key | nyxus | 32 | reference | 423,161 | 423,304 | +143 |
| db-with-row-hit | Database.with_row | hylix | 32 | reference | 592,401 | 592,523 | +122 |
| db-with-row-hit | Database.with_row | hylix | 1024 | reference | 675,840 | 675,962 | +122 |
| db-with-row-hit | Database.with_row | minima | 32 | reference | 504,762 | 504,910 | +148 |
| db-with-row-hit | Database.with_row | minima | 1024 | reference | 584,878 | 585,026 | +148 |
| db-with-row-hit | Database.with_row | nyxus | 32 | reference | 423,404 | 423,564 | +160 |
| db-with-row-hit | Database.with_row | nyxus | 1024 | reference | 503,526 | 503,686 | +160 |
| db-with-row-miss | Database.with_row | hylix | 32 | reference | 591,537 | 591,671 | +134 |
| db-with-row-miss | Database.with_row | minima | 32 | reference | 423,967 | 424,133 | +166 |
| db-with-row-miss | Database.with_row | nyxus | 32 | reference | 423,990 | 424,150 | +160 |
| descending-tie-order | TableRead.index_rows, Descending | hylix | 32 | reference | 600,727 | 603,844 | +3,117 |
| descending-tie-order | TableRead.index_rows, Descending | minima | 32 | reference | 589,644 | 591,565 | +1,921 |
| descending-tie-order | TableRead.index_rows, Descending | nyxus | 32 | reference | 425,408 | 427,119 | +1,711 |
| empty-nonempty | TableRead.is_empty | hylix | 32 | reference | 588,824 | 589,231 | +407 |
| empty-nonempty | TableRead.is_empty | hylix | 1024 | reference | 588,522 | 588,929 | +407 |
| empty-nonempty | TableRead.is_empty | minima | 32 | reference | 422,540 | 422,960 | +420 |
| empty-nonempty | TableRead.is_empty | minima | 1024 | reference | 422,540 | 422,960 | +420 |
| empty-nonempty | TableRead.is_empty | nyxus | 32 | reference | 422,547 | 422,952 | +405 |
| empty-nonempty | TableRead.is_empty | nyxus | 1024 | reference | 422,547 | 422,952 | +405 |
| empty-zero | TableRead.is_empty | hylix | 32 | reference | 932,957 | 933,364 | +407 |
| empty-zero | TableRead.is_empty | minima | 32 | reference | 422,540 | 422,960 | +420 |
| empty-zero | TableRead.is_empty | nyxus | 32 | reference | 422,547 | 422,952 | +405 |
| entries-bounds | IndexView.entries, Iterator.next | hylix | 32 | reference | 602,738 | 605,165 | +2,427 |
| entries-bounds | IndexView.entries, Iterator.next | minima | 32 | reference | 425,943 | 426,965 | +1,022 |
| entries-bounds | IndexView.entries, Iterator.next | nyxus | 32 | reference | 425,864 | 426,965 | +1,101 |
| entries-country-after | IndexView.entries, Iterator.next | hylix | 32 | reference | 606,738 | 609,160 | +2,422 |
| entries-country-after | IndexView.entries, Iterator.next | minima | 32 | reference | 426,872 | 427,870 | +998 |
| entries-country-after | IndexView.entries, Iterator.next | nyxus | 32 | reference | 426,793 | 427,870 | +1,077 |
| entries-empty | IndexView.entries, Iterator.next | hylix | 32 | reference | 933,263 | 935,636 | +2,373 |
| entries-empty | IndexView.entries, Iterator.next | minima | 32 | reference | 422,704 | 423,966 | +1,262 |
| entries-empty | IndexView.entries, Iterator.next | nyxus | 32 | reference | 422,713 | 423,966 | +1,253 |
| entries-hint-exhausted | IndexView.entries, Iterator.size_hint | hylix | 32 | reference | 937,570 | 936,705 | -865 |
| entries-hint-exhausted | IndexView.entries, Iterator.size_hint | minima | 32 | reference | 504,629 | 505,136 | +507 |
| entries-hint-exhausted | IndexView.entries, Iterator.size_hint | nyxus | 32 | reference | 505,780 | 506,278 | +498 |
| entries-hint-filter | IndexView.entries, Iterator.size_hint | hylix | 32 | reference | 601,589 | 600,764 | -825 |
| entries-hint-filter | IndexView.entries, Iterator.size_hint | minima | 32 | reference | 506,084 | 506,623 | +539 |
| entries-hint-filter | IndexView.entries, Iterator.size_hint | nyxus | 32 | reference | 507,235 | 507,765 | +530 |
| entries-hint-initial | IndexView.entries, Iterator.size_hint | hylix | 32 | reference | 591,954 | 597,627 | +5,673 |
| entries-hint-initial | IndexView.entries, Iterator.size_hint | minima | 32 | reference | 504,302 | 505,257 | +955 |
| entries-hint-initial | IndexView.entries, Iterator.size_hint | nyxus | 32 | reference | 505,453 | 506,399 | +946 |
| entries-hint-partial | IndexView.entries, Iterator.size_hint | hylix | 32 | reference | 601,589 | 600,764 | -825 |
| entries-hint-partial | IndexView.entries, Iterator.size_hint | minima | 32 | reference | 506,084 | 506,623 | +539 |
| entries-hint-partial | IndexView.entries, Iterator.size_hint | nyxus | 32 | reference | 507,235 | 507,765 | +530 |
| entries-score | IndexView.entries, Iterator.next | hylix | 32 | reference | 625,128 | 629,143 | +4,015 |
| entries-score | IndexView.entries, Iterator.next | hylix | 1024 | reference | 1,017,190 | 1,024,306 | +7,116 |
| entries-score | IndexView.entries, Iterator.next | minima | 32 | reference | 430,355 | 431,178 | +823 |
| entries-score | IndexView.entries, Iterator.next | minima | 1024 | reference | 764,896 | 764,522 | -374 |
| entries-score | IndexView.entries, Iterator.next | nyxus | 32 | reference | 430,012 | 431,178 | +1,166 |
| entries-score | IndexView.entries, Iterator.next | nyxus | 1024 | reference | 843,805 | 844,522 | +717 |
| entries-text | IndexView.entries, Iterator.next | hylix | 32 | reference | 624,183 | 631,657 | +7,474 |
| entries-text | IndexView.entries, Iterator.next | minima | 32 | reference | 432,987 | 433,298 | +311 |
| entries-text | IndexView.entries, Iterator.next | nyxus | 32 | reference | 432,820 | 433,296 | +476 |
| entries-zero | IndexView.entries, Iterator.next | hylix | 32 | reference | 588,810 | 596,349 | +7,539 |
| entries-zero | IndexView.entries, Iterator.next | minima | 32 | reference | 422,526 | 423,877 | +1,351 |
| entries-zero | IndexView.entries, Iterator.next | nyxus | 32 | reference | 422,533 | 423,877 | +1,344 |
| frame-hit |  | hylix | 32 | reference | 342,479 | 342,616 | +137 |
| frame-hit |  | hylix | 1024 | reference | 342,479 | 342,616 | +137 |
| frame-hit |  | minima | 32 | reference | 261,780 | 261,905 | +125 |
| frame-hit |  | minima | 1024 | reference | 261,780 | 261,905 | +125 |
| frame-hit |  | nyxus | 32 | reference | 261,776 | 261,913 | +137 |
| frame-hit |  | nyxus | 1024 | reference | 261,776 | 261,913 | +137 |
| index-empty | IndexView.is_empty | hylix | 32 | reference | 588,839 | 588,949 | +110 |
| index-empty | IndexView.is_empty | hylix | 1024 | reference | 588,537 | 588,647 | +110 |
| index-empty | IndexView.is_empty | minima | 32 | reference | 422,555 | 422,670 | +115 |
| index-empty | IndexView.is_empty | minima | 1024 | reference | 422,555 | 422,670 | +115 |
| index-empty | IndexView.is_empty | nyxus | 32 | reference | 422,562 | 422,670 | +108 |
| index-empty | IndexView.is_empty | nyxus | 1024 | reference | 422,562 | 422,670 | +108 |
| index-empty-zero | IndexView.is_empty | hylix | 32 | reference | 932,972 | 933,082 | +110 |
| index-empty-zero | IndexView.is_empty | minima | 32 | reference | 422,555 | 422,670 | +115 |
| index-empty-zero | IndexView.is_empty | nyxus | 32 | reference | 422,562 | 422,670 | +108 |
| index-first-hit | IndexView.first | hylix | 32 | reference | 596,594 | 596,663 | +69 |
| index-first-hit | IndexView.first | minima | 32 | reference | 424,317 | 424,389 | +72 |
| index-first-hit | IndexView.first | nyxus | 32 | reference | 424,324 | 424,391 | +67 |
| index-first-miss | IndexView.first | hylix | 32 | reference | 596,245 | 596,320 | +75 |
| index-first-miss | IndexView.first | minima | 32 | reference | 423,489 | 423,567 | +78 |
| index-first-miss | IndexView.first | nyxus | 32 | reference | 423,496 | 423,569 | +73 |
| index-first-name | IndexView.first | hylix | 32 | reference | 606,789 | 606,875 | +86 |
| index-first-name | IndexView.first | minima | 32 | reference | 510,023 | 510,114 | +91 |
| index-first-name | IndexView.first | nyxus | 32 | reference | 510,263 | 510,345 | +82 |
| index-length | IndexView.len | hylix | 32 | reference | 588,837 | 588,947 | +110 |
| index-length | IndexView.len | hylix | 1024 | reference | 588,735 | 588,845 | +110 |
| index-length | IndexView.len | minima | 32 | reference | 422,553 | 422,666 | +113 |
| index-length | IndexView.len | minima | 1024 | reference | 422,753 | 422,866 | +113 |
| index-length | IndexView.len | nyxus | 32 | reference | 422,560 | 422,666 | +106 |
| index-length | IndexView.len | nyxus | 1024 | reference | 422,760 | 422,866 | +106 |
| index-length-zero | IndexView.len | hylix | 32 | reference | 932,970 | 933,080 | +110 |
| index-length-zero | IndexView.len | minima | 32 | reference | 422,553 | 422,666 | +113 |
| index-length-zero | IndexView.len | nyxus | 32 | reference | 422,560 | 422,666 | +106 |
| index-rows-bounds | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 625,220 | 628,154 | +2,934 |
| index-rows-bounds | TableRead.index_rows, Iterator.next | minima | 32 | reference | 599,668 | 601,737 | +2,069 |
| index-rows-bounds | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 428,589 | 430,086 | +1,497 |
| index-rows-country-after | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 629,617 | 632,546 | +2,929 |
| index-rows-country-after | TableRead.index_rows, Iterator.next | minima | 32 | reference | 599,857 | 601,902 | +2,045 |
| index-rows-country-after | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 428,778 | 430,251 | +1,473 |
| index-rows-empty | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 933,263 | 935,678 | +2,415 |
| index-rows-empty | TableRead.index_rows, Iterator.next | minima | 32 | reference | 422,704 | 424,061 | +1,357 |
| index-rows-empty | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 422,713 | 423,987 | +1,274 |
| index-rows-score | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 714,650 | 720,531 | +5,881 |
| index-rows-score | TableRead.index_rows, Iterator.next | hylix | 1024 | reference | 2,098,322 | 2,111,189 | +12,867 |
| index-rows-score | TableRead.index_rows, Iterator.next | minima | 32 | reference | 644,054 | 648,908 | +4,854 |
| index-rows-score | TableRead.index_rows, Iterator.next | minima | 1024 | reference | 1,199,547 | 1,211,536 | +11,989 |
| index-rows-score | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 439,711 | 442,370 | +2,659 |
| index-rows-score | TableRead.index_rows, Iterator.next | nyxus | 1024 | reference | 980,956 | 986,301 | +5,345 |
| index-rows-text | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 664,495 | 671,961 | +7,466 |
| index-rows-text | TableRead.index_rows, Iterator.next | minima | 32 | reference | 613,945 | 615,623 | +1,678 |
| index-rows-text | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 431,778 | 432,292 | +514 |
| index-rows-zero | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 588,810 | 596,358 | +7,548 |
| index-rows-zero | TableRead.index_rows, Iterator.next | minima | 32 | reference | 422,526 | 423,892 | +1,366 |
| index-rows-zero | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 422,533 | 423,890 | +1,357 |
| index-scan-bounds | IndexView.scan, Iterator.next | hylix | 32 | reference | 602,680 | 603,041 | +361 |
| index-scan-bounds | IndexView.scan, Iterator.next | minima | 32 | reference | 425,887 | 506,922 | +81,035 |
| index-scan-bounds | IndexView.scan, Iterator.next | nyxus | 32 | reference | 425,808 | 507,155 | +81,347 |
| index-scan-country-after | IndexView.scan, Iterator.next | hylix | 32 | reference | 606,680 | 607,035 | +355 |
| index-scan-country-after | IndexView.scan, Iterator.next | minima | 32 | reference | 426,816 | 507,829 | +81,013 |
| index-scan-country-after | IndexView.scan, Iterator.next | nyxus | 32 | reference | 426,737 | 508,062 | +81,325 |
| index-scan-empty | IndexView.scan, Iterator.next | hylix | 32 | reference | 933,263 | 936,774 | +3,511 |
| index-scan-empty | IndexView.scan, Iterator.next | minima | 32 | reference | 422,704 | 506,233 | +83,529 |
| index-scan-empty | IndexView.scan, Iterator.next | nyxus | 32 | reference | 422,713 | 506,233 | +83,520 |
| index-scan-score | IndexView.scan, Iterator.next | hylix | 32 | reference | 624,872 | 625,671 | +799 |
| index-scan-score | IndexView.scan, Iterator.next | hylix | 1024 | reference | 1,016,396 | 1,010,005 | -6,391 |
| index-scan-score | IndexView.scan, Iterator.next | minima | 32 | reference | 430,099 | 510,732 | +80,633 |
| index-scan-score | IndexView.scan, Iterator.next | minima | 1024 | reference | 764,104 | 838,555 | +74,451 |
| index-scan-score | IndexView.scan, Iterator.next | nyxus | 32 | reference | 429,756 | 510,732 | +80,976 |
| index-scan-score | IndexView.scan, Iterator.next | nyxus | 1024 | reference | 843,013 | 918,555 | +75,542 |
| index-scan-text | IndexView.scan, Iterator.next | hylix | 32 | reference | 624,061 | 624,544 | +483 |
| index-scan-text | IndexView.scan, Iterator.next | minima | 32 | reference | 432,873 | 513,689 | +80,816 |
| index-scan-text | IndexView.scan, Iterator.next | nyxus | 32 | reference | 432,706 | 513,687 | +80,981 |
| index-scan-zero | IndexView.scan, Iterator.next | hylix | 32 | reference | 588,810 | 589,096 | +286 |
| index-scan-zero | IndexView.scan, Iterator.next | minima | 32 | reference | 422,526 | 422,819 | +293 |
| index-scan-zero | IndexView.scan, Iterator.next | nyxus | 32 | reference | 422,533 | 422,819 | +286 |
| index-view | TableRead.index | hylix | 32 | reference | 588,776 | 588,906 | +130 |
| index-view | TableRead.index | minima | 32 | reference | 422,492 | 422,627 | +135 |
| index-view | TableRead.index | nyxus | 32 | reference | 422,499 | 422,627 | +128 |
| insert-bad-canonical-null | Database.insert | hylix | 32 | reference | 591,021 | 672,527 | +81,506 |
| insert-bad-canonical-null | Database.insert | minima | 32 | flat | 505,061 | 505,374 | +313 |
| insert-bad-canonical-null | Database.insert | nyxus | 32 | reference | 505,057 | 505,278 | +221 |
| insert-batch-0 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 342,695 | 422,827 | +80,132 |
| insert-batch-0 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 261,984 | 261,832 | -152 |
| insert-batch-0 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 261,992 | 261,840 | -152 |
| insert-batch-1 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 907,110 | 1,069,697 | +162,587 |
| insert-batch-1 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,004,355 | 1,005,624 | +1,269 |
| insert-batch-1 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 845,172 | 846,476 | +1,304 |
| insert-batch-100 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | flat | 9,172,060 | 9,588,447 | +416,387 |
| insert-batch-100 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 3,074,996 | 3,204,001 | +129,005 |
| insert-batch-100 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | flat | 2,823,137 | 3,339,441 | +516,304 |
| insert-batch-16 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | flat | 2,015,608 | 2,228,829 | +213,221 |
| insert-batch-16 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,279,217 | 1,295,390 | +16,173 |
| insert-batch-16 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 1,105,439 | 1,124,069 | +18,630 |
| insert-batch-failure-0 | Database.insert_many | hylix | 32 | reference | 910,466 | 749,202 | -161,264 |
| insert-batch-failure-0 | Database.insert_many | minima | 32 | reference | 580,034 | 581,028 | +994 |
| insert-batch-failure-0 | Database.insert_many | nyxus | 32 | reference | 579,772 | 579,928 | +156 |
| insert-batch-failure-15 | Database.insert_many | hylix | 32 | flat | 1,945,744 | 2,157,174 | +211,430 |
| insert-batch-failure-15 | Database.insert_many | minima | 32 | reference | 1,268,264 | 1,284,393 | +16,129 |
| insert-batch-failure-15 | Database.insert_many | nyxus | 32 | reference | 1,095,119 | 1,112,714 | +17,595 |
| insert-batch-failure-7 | Database.insert_many | hylix | 32 | flat | 1,384,991 | 1,565,869 | +180,878 |
| insert-batch-failure-7 | Database.insert_many | minima | 32 | reference | 1,148,736 | 1,156,413 | +7,677 |
| insert-batch-failure-7 | Database.insert_many | nyxus | 32 | reference | 982,291 | 990,392 | +8,101 |
| insert-batch-suffix | Database.insert_many | hylix | 32 | flat | 1,381,116 | 1,561,181 | +180,065 |
| insert-batch-suffix | Database.insert_many | minima | 32 | reference | 1,147,643 | 1,154,474 | +6,831 |
| insert-batch-suffix | Database.insert_many | nyxus | 32 | reference | 981,696 | 989,729 | +8,033 |
| insert-duplicate | Database.insert | hylix | 32 | reference | 835,312 | 674,318 | -160,994 |
| insert-duplicate | Database.insert | minima | 32 | reference | 504,843 | 505,827 | +984 |
| insert-duplicate | Database.insert | nyxus | 32 | reference | 504,621 | 504,786 | +165 |
| insert-four-minimum | Database.insert | hylix | 32 | reference | 904,981 | 1,068,024 | +163,043 |
| insert-four-minimum | Database.insert | minima | 32 | reference | 998,874 | 1,000,255 | +1,381 |
| insert-four-minimum | Database.insert | nyxus | 32 | reference | 839,755 | 841,049 | +1,294 |
| insert-invalid-age | Database.insert | hylix | 32 | reference | 834,834 | 674,079 | -160,755 |
| insert-invalid-age | Database.insert | minima | 32 | reference | 505,486 | 505,493 | +7 |
| insert-invalid-age | Database.insert | nyxus | 32 | reference | 505,622 | 505,667 | +45 |
| insert-long-name | Database.insert | hylix | 32 | reference | 343,520 | 423,891 | +80,371 |
| insert-long-name | Database.insert | minima | 32 | reference | 342,812 | 342,810 | -2 |
| insert-long-name | Database.insert | nyxus | 32 | reference | 343,957 | 343,963 | +6 |
| insert-missing-parent | Database.insert | hylix | 32 | reference | 684,310 | 765,811 | +81,501 |
| insert-missing-parent | Database.insert | minima | 32 | flat | 505,459 | 505,729 | +270 |
| insert-missing-parent | Database.insert | nyxus | 32 | reference | 505,430 | 505,604 | +174 |
| insert-self-reference | Database.insert | hylix | 32 | reference | 950,055 | 1,032,397 | +82,342 |
| insert-self-reference | Database.insert | minima | 32 | reference | 989,422 | 990,257 | +835 |
| insert-self-reference | Database.insert | nyxus | 32 | reference | 829,956 | 830,138 | +182 |
| insert-sparse-absent | Database.insert | hylix | 32 | reference | 848,730 | 1,011,290 | +162,560 |
| insert-sparse-absent | Database.insert | minima | 32 | reference | 987,805 | 988,899 | +1,094 |
| insert-sparse-absent | Database.insert | nyxus | 32 | flat | 828,662 | 829,562 | +900 |
| insert-table-0 | Database.insert | hylix | 32 | reference | 848,349 | 1,010,858 | +162,509 |
| insert-table-0 | Database.insert | hylix | 1024 | reference | 1,331,185 | 1,493,694 | +162,509 |
| insert-table-0 | Database.insert | minima | 32 | reference | 907,266 | 908,859 | +1,593 |
| insert-table-0 | Database.insert | minima | 1024 | reference | 826,575 | 828,920 | +2,345 |
| insert-table-0 | Database.insert | nyxus | 32 | reference | 828,557 | 829,418 | +861 |
| insert-table-0 | Database.insert | nyxus | 1024 | reference | 746,076 | 747,311 | +1,235 |
| insert-table-1 | Database.insert | hylix | 32 | reference | 859,152 | 1,021,722 | +162,570 |
| insert-table-1 | Database.insert | minima | 32 | reference | 988,399 | 989,501 | +1,102 |
| insert-table-1 | Database.insert | nyxus | 32 | flat | 829,298 | 830,160 | +862 |
| insert-table-10 | Database.insert | hylix | 32 | reference | 860,935 | 1,023,562 | +162,627 |
| insert-table-10 | Database.insert | minima | 32 | reference | 988,555 | 989,699 | +1,144 |
| insert-table-10 | Database.insert | nyxus | 32 | reference | 829,448 | 830,293 | +845 |
| insert-table-11 | Database.insert | hylix | 32 | reference | 848,406 | 1,010,969 | +162,563 |
| insert-table-11 | Database.insert | minima | 32 | reference | 907,717 | 908,882 | +1,165 |
| insert-table-11 | Database.insert | nyxus | 32 | reference | 828,643 | 829,444 | +801 |
| insert-table-2 | Database.insert | hylix | 32 | reference | 904,981 | 1,068,024 | +163,043 |
| insert-table-2 | Database.insert | hylix | 1024 | flat | 2,148,263 | 2,448,565 | +300,302 |
| insert-table-2 | Database.insert | minima | 32 | reference | 998,874 | 1,000,255 | +1,381 |
| insert-table-2 | Database.insert | minima | 1024 | reference | 1,163,039 | 1,165,172 | +2,133 |
| insert-table-2 | Database.insert | nyxus | 32 | reference | 839,755 | 841,049 | +1,294 |
| insert-table-2 | Database.insert | nyxus | 1024 | reference | 1,162,186 | 1,163,818 | +1,632 |
| insert-table-3 | Database.insert | hylix | 32 | reference | 884,511 | 1,052,843 | +168,332 |
| insert-table-3 | Database.insert | minima | 32 | reference | 1,005,819 | 1,008,434 | +2,615 |
| insert-table-3 | Database.insert | nyxus | 32 | flat | 838,790 | 848,741 | +9,951 |
| insert-table-4 | Database.insert | hylix | 32 | reference | 859,117 | 1,021,683 | +162,566 |
| insert-table-4 | Database.insert | minima | 32 | reference | 988,367 | 989,469 | +1,102 |
| insert-table-4 | Database.insert | nyxus | 32 | flat | 829,221 | 830,128 | +907 |
| insert-unique | Database.insert | hylix | 32 | reference | 840,948 | 688,037 | -152,911 |
| insert-unique | Database.insert | minima | 32 | reference | 506,696 | 510,253 | +3,557 |
| insert-unique | Database.insert | nyxus | 32 | reference | 506,784 | 510,057 | +3,273 |
| key-codec | Key.encode, Key.decode | hylix | 32 | reference | 343,597 | 343,544 | -53 |
| key-codec | Key.encode, Key.decode | minima | 32 | reference | 262,916 | 262,851 | -65 |
| key-codec | Key.encode, Key.decode | nyxus | 32 | reference | 262,912 | 262,859 | -53 |
| length-nonempty | TableRead.len | hylix | 32 | reference | 588,822 | 589,229 | +407 |
| length-nonempty | TableRead.len | hylix | 1024 | reference | 588,720 | 589,127 | +407 |
| length-nonempty | TableRead.len | minima | 32 | reference | 422,538 | 422,958 | +420 |
| length-nonempty | TableRead.len | minima | 1024 | reference | 422,738 | 423,158 | +420 |
| length-nonempty | TableRead.len | nyxus | 32 | reference | 422,545 | 422,950 | +405 |
| length-nonempty | TableRead.len | nyxus | 1024 | reference | 422,745 | 423,150 | +405 |
| length-zero | TableRead.len | hylix | 32 | reference | 932,955 | 933,362 | +407 |
| length-zero | TableRead.len | minima | 32 | reference | 422,538 | 422,958 | +420 |
| length-zero | TableRead.len | nyxus | 32 | reference | 422,545 | 422,950 | +405 |
| lookup-error | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 599,130 | 599,964 | +834 |
| lookup-error | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 588,834 | 589,812 | +978 |
| lookup-error | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 505,826 | 506,675 | +849 |
| lookup-filter | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 611,932 | 613,112 | +1,180 |
| lookup-filter | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 598,994 | 600,409 | +1,415 |
| lookup-filter | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 511,555 | 512,750 | +1,195 |
| lookup-hint-exhausted | TableRead.lookup, Iterator.size_hint | hylix | 32 | reference | 935,585 | 936,308 | +723 |
| lookup-hint-exhausted | TableRead.lookup, Iterator.size_hint | minima | 32 | reference | 505,011 | 505,694 | +683 |
| lookup-hint-exhausted | TableRead.lookup, Iterator.size_hint | nyxus | 32 | reference | 506,075 | 506,740 | +665 |
| lookup-hint-filter | TableRead.lookup, Iterator.size_hint | hylix | 32 | reference | 597,650 | 598,301 | +651 |
| lookup-hint-filter | TableRead.lookup, Iterator.size_hint | minima | 32 | reference | 588,821 | 589,519 | +698 |
| lookup-hint-filter | TableRead.lookup, Iterator.size_hint | nyxus | 32 | reference | 507,151 | 507,799 | +648 |
| lookup-hint-initial | TableRead.lookup, Iterator.size_hint | hylix | 32 | reference | 590,432 | 590,911 | +479 |
| lookup-hint-initial | TableRead.lookup, Iterator.size_hint | minima | 32 | reference | 504,146 | 504,638 | +492 |
| lookup-hint-initial | TableRead.lookup, Iterator.size_hint | nyxus | 32 | reference | 505,295 | 505,772 | +477 |
| lookup-hint-partial | TableRead.lookup, Iterator.size_hint | hylix | 32 | reference | 597,273 | 597,891 | +618 |
| lookup-hint-partial | TableRead.lookup, Iterator.size_hint | minima | 32 | reference | 588,407 | 589,101 | +694 |
| lookup-hint-partial | TableRead.lookup, Iterator.size_hint | nyxus | 32 | reference | 506,771 | 507,393 | +622 |
| lookup-ordered | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 606,487 | 607,491 | +1,004 |
| lookup-ordered | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 594,384 | 595,590 | +1,206 |
| lookup-ordered | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 509,770 | 510,775 | +1,005 |
| lookup-prefix | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 598,387 | 599,093 | +706 |
| lookup-prefix | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 590,340 | 591,120 | +780 |
| lookup-prefix | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 508,471 | 509,168 | +697 |
| lookup-take | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 598,378 | 599,035 | +657 |
| lookup-take | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 590,331 | 591,062 | +731 |
| lookup-take | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 508,462 | 509,123 | +661 |
| lookup-zero | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 590,030 | 590,506 | +476 |
| lookup-zero | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 503,744 | 504,231 | +487 |
| lookup-zero | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 504,893 | 505,367 | +474 |
| migration-12 | migration.migrate, migration.Owned, migration.New | hylix | 32 | flat | 19,776,398 | 43,459,892 | +23,683,494 |
| migration-12 | migration.migrate, migration.Owned, migration.New | nyxus | 32 | flat | 35,097,946 | 125,277,261 | +90,179,315 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | hylix | 32 | flat | 20,822,135 | 42,906,217 | +22,084,082 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | hylix | 1024 | flat | 91,428,302 | 114,566,255 | +23,137,953 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | minima | 32 | flat | 41,071,887 | 166,678,510 | +125,606,623 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | minima | 1024 | flat | 76,652,105 | 201,873,507 | +125,221,402 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | nyxus | 32 | flat | 35,495,972 | 125,404,036 | +89,908,064 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | nyxus | 1024 | flat | 69,356,241 | 159,555,092 | +90,198,851 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | hylix | 32 | flat | 19,553,146 | 44,056,760 | +24,503,614 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | hylix | 1024 | flat | 28,271,098 | 142,924,543 | +114,653,445 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | minima | 32 | flat | 40,848,542 | 166,735,630 | +125,887,088 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | minima | 1024 | flat | 45,886,151 | 192,337,586 | +146,451,435 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | nyxus | 32 | flat | 35,103,175 | 125,267,978 | +90,164,803 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | nyxus | 1024 | flat | 38,503,513 | 148,814,238 | +110,310,725 |
| migration-22 | migration.migrate, migration.Consume, migration.New | hylix | 32 | flat | 19,553,146 | 43,234,256 | +23,681,110 |
| migration-22 | migration.migrate, migration.Consume, migration.New | hylix | 1024 | flat | 28,271,098 | 121,697,474 | +93,426,376 |
| migration-22 | migration.migrate, migration.Consume, migration.New | minima | 32 | flat | 40,848,670 | 166,735,848 | +125,887,178 |
| migration-22 | migration.migrate, migration.Consume, migration.New | minima | 1024 | flat | 45,890,247 | 192,345,740 | +146,455,493 |
| migration-22 | migration.migrate, migration.Consume, migration.New | nyxus | 32 | flat | 35,103,303 | 125,281,722 | +90,178,419 |
| migration-22 | migration.migrate, migration.Consume, migration.New | nyxus | 1024 | flat | 38,507,609 | 147,840,655 | +109,333,046 |
| migration-23 | migration.migrate, migration.Drop, migration.New | hylix | 32 | flat | 19,398,677 | 41,539,021 | +22,140,344 |
| migration-23 | migration.migrate, migration.Drop, migration.New | minima | 32 | flat | 40,508,477 | 166,117,843 | +125,609,366 |
| migration-23 | migration.migrate, migration.Drop, migration.New | nyxus | 32 | flat | 35,060,499 | 124,965,800 | +89,905,301 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | hylix | 32 | flat | 21,052,568 | 44,365,023 | +23,312,455 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | hylix | 1024 | flat | 96,002,255 | 160,995,130 | +64,992,875 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | minima | 32 | flat | 41,100,030 | 167,128,735 | +126,028,705 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | minima | 1024 | flat | 77,837,052 | 212,056,310 | +134,219,258 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | nyxus | 32 | flat | 35,505,301 | 125,493,086 | +89,987,785 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | nyxus | 1024 | flat | 70,399,726 | 165,363,308 | +94,963,582 |
| migration-26 | migration.migrate, migration.Seed, migration.New, migration.TableSink.store | hylix | 32 | flat | 20,000,513 | 42,151,681 | +22,151,168 |
| migration-26 | migration.migrate, migration.Seed, migration.New, migration.TableSink.store | minima | 32 | flat | 40,941,912 | 166,576,239 | +125,634,327 |
| migration-26 | migration.migrate, migration.Seed, migration.New, migration.TableSink.store | nyxus | 32 | flat | 35,300,040 | 125,216,052 | +89,916,012 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | hylix | 32 | flat | 18,318,981 | 35,121,978 | +16,802,997 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | hylix | 1024 | flat | 106,775,445 | 143,345,239 | +36,569,794 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | minima | 32 | flat | 29,054,950 | 122,949,786 | +93,894,836 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | minima | 1024 | flat | 72,744,007 | 165,323,832 | +92,579,825 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | nyxus | 32 | flat | 25,221,727 | 93,126,328 | +67,904,601 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | nyxus | 1024 | flat | 63,515,578 | 132,171,365 | +68,655,787 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | hylix | 32 | flat | 17,541,240 | 38,266,744 | +20,725,504 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | hylix | 1024 | flat | 26,259,192 | 137,134,527 | +110,875,335 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | minima | 32 | flat | 34,621,764 | 144,365,474 | +109,743,710 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | minima | 1024 | flat | 39,659,373 | 169,967,430 | +130,308,057 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | nyxus | 32 | flat | 29,763,042 | 108,508,627 | +78,745,585 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | nyxus | 1024 | flat | 33,163,380 | 132,054,887 | +98,891,507 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | hylix | 32 | flat | 16,296,519 | 30,222,687 | +13,926,168 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | hylix | 1024 | flat | 16,443,563 | 30,361,156 | +13,917,593 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | minima | 32 | flat | 28,074,475 | 99,734,626 | +71,660,151 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | minima | 1024 | flat | 29,209,001 | 100,869,874 | +71,660,873 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | nyxus | 32 | flat | 24,711,120 | 74,972,013 | +50,260,893 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | nyxus | 1024 | flat | 26,306,924 | 76,452,095 | +50,145,171 |
| minima-resource-construction | Resources.minima | minima | 32 | reference | 507,497 | 507,497 | +0 |
| minima-root | Database.minima_root | minima | 32 | reference | 582,606 | 1,545,182 | +962,576 |
| owning-body | Database.with_row, Ownership.payload | hylix | 32 | reference | 593,969 | 594,089 | +120 |
| owning-body | Database.with_row, Ownership.payload | nyxus | 32 | reference | 424,044 | 424,195 | +151 |
| owning-contains | Database.contains_key, Ownership.payload | hylix | 32 | reference | 588,941 | 589,102 | +161 |
| owning-contains | Database.contains_key, Ownership.payload | nyxus | 32 | reference | 422,599 | 422,745 | +146 |
| owning-projected | Database.with_row, Ownership.payload | hylix | 32 | reference | 591,113 | 591,238 | +125 |
| owning-projected | Database.with_row, Ownership.payload | nyxus | 32 | reference | 423,377 | 423,527 | +150 |
| owning-replace | Database.replace, Ownership.retire | hylix | 32 | reference | 864,527 | 1,029,535 | +165,008 |
| owning-replace | Database.replace, Ownership.retire | nyxus | 32 | flat | 833,692 | 834,920 | +1,228 |
| plan-accessors-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 364,867 | 364,619 | -248 |
| plan-accessors-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 363,229 | 362,975 | -254 |
| plan-accessors-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 364,182 | 363,934 | -248 |
| plan-accessors-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 343,259 | 343,102 | -157 |
| plan-accessors-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 262,574 | 262,411 | -163 |
| plan-accessors-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 262,574 | 262,417 | -157 |
| plan-accessors-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 369,076 | 368,759 | -317 |
| plan-accessors-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 367,205 | 366,882 | -323 |
| plan-accessors-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 368,391 | 368,074 | -317 |
| plan-accessors-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 363,341 | 363,208 | -133 |
| plan-accessors-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 361,703 | 361,564 | -139 |
| plan-accessors-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 362,656 | 362,523 | -133 |
| planner-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 364,867 | 364,619 | -248 |
| planner-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 363,229 | 362,975 | -254 |
| planner-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 364,182 | 363,934 | -248 |
| planner-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 343,259 | 343,102 | -157 |
| planner-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 262,574 | 262,411 | -163 |
| planner-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 262,574 | 262,417 | -157 |
| planner-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 369,076 | 368,759 | -317 |
| planner-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 367,205 | 366,882 | -323 |
| planner-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 368,391 | 368,074 | -317 |
| planner-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 363,341 | 363,208 | -133 |
| planner-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 361,703 | 361,564 | -139 |
| planner-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 362,656 | 362,523 | -133 |
| query-view | TableRead.query | hylix | 32 | reference | 588,776 | 588,636 | -140 |
| query-view | TableRead.query | minima | 32 | reference | 422,492 | 422,328 | -164 |
| query-view | TableRead.query | nyxus | 32 | reference | 422,499 | 422,336 | -163 |
| read-empty-hit | Database.read | hylix | 32 | reference | 588,769 | 589,176 | +407 |
| read-empty-hit | Database.read | hylix | 1024 | reference | 588,467 | 588,874 | +407 |
| read-empty-hit | Database.read | minima | 32 | reference | 422,485 | 422,905 | +420 |
| read-empty-hit | Database.read | minima | 1024 | reference | 422,485 | 422,905 | +420 |
| read-empty-hit | Database.read | nyxus | 32 | reference | 422,492 | 422,897 | +405 |
| read-empty-hit | Database.read | nyxus | 1024 | reference | 422,492 | 422,897 | +405 |
| relationship-cascade | Database.remove_with_effects, Foreign.cascade | hylix | 32 | reference | 981,050 | 988,608 | +7,558 |
| relationship-cascade | Database.remove_with_effects, Foreign.cascade | minima | 32 | reference | 839,280 | 843,694 | +4,414 |
| relationship-cascade | Database.remove_with_effects, Foreign.cascade | nyxus | 32 | reference | 512,397 | 519,707 | +7,310 |
| relationship-cascade-bound-bytes | Database.remove_with_effects | hylix | 32 | reference | 587,731 | 587,964 | +233 |
| relationship-cascade-bound-bytes | Database.remove_with_effects | minima | 32 | reference | 502,789 | 502,957 | +168 |
| relationship-cascade-bound-bytes | Database.remove_with_effects | nyxus | 32 | reference | 422,271 | 422,519 | +248 |
| relationship-cascade-bound-edges | Database.remove_with_effects | hylix | 32 | reference | 679,300 | 679,771 | +471 |
| relationship-cascade-bound-edges | Database.remove_with_effects | minima | 32 | reference | 508,645 | 509,024 | +379 |
| relationship-cascade-bound-edges | Database.remove_with_effects | nyxus | 32 | reference | 507,388 | 507,926 | +538 |
| relationship-cascade-bound-rows | Database.remove_with_effects | hylix | 32 | reference | 679,385 | 679,808 | +423 |
| relationship-cascade-bound-rows | Database.remove_with_effects | minima | 32 | reference | 508,299 | 508,630 | +331 |
| relationship-cascade-bound-rows | Database.remove_with_effects | nyxus | 32 | reference | 507,042 | 507,532 | +490 |
| relationship-cycle-diamond | Database.remove_with_effects, Cascade.dedup | hylix | 32 | reference | 994,542 | 1,003,070 | +8,528 |
| relationship-cycle-diamond | Database.remove_with_effects, Cascade.dedup | minima | 32 | reference | 687,349 | 692,028 | +4,679 |
| relationship-cycle-diamond | Database.remove_with_effects, Cascade.dedup | nyxus | 32 | reference | 516,999 | 525,289 | +8,290 |
| relationship-null | Database.remove_with_effects, Foreign.null | hylix | 32 | reference | 996,242 | 1,008,963 | +12,721 |
| relationship-null | Database.remove_with_effects, Foreign.null | minima | 32 | reference | 851,669 | 863,705 | +12,036 |
| relationship-null | Database.remove_with_effects, Foreign.null | nyxus | 32 | reference | 526,816 | 538,064 | +11,248 |
| relationship-null-alias | Database.remove | hylix | 32 | reference | 996,242 | 1,009,103 | +12,861 |
| relationship-null-alias | Database.remove | minima | 32 | reference | 851,669 | 863,845 | +12,176 |
| relationship-null-alias | Database.remove | nyxus | 32 | reference | 526,816 | 538,204 | +11,388 |
| relationship-null-conflict | Database.remove_with_effects, Foreign.null-conflict | hylix | 32 | reference | 709,088 | 712,286 | +3,198 |
| relationship-null-conflict | Database.remove_with_effects, Foreign.null-conflict | minima | 32 | reference | 600,785 | 605,166 | +4,381 |
| relationship-null-conflict | Database.remove_with_effects, Foreign.null-conflict | nyxus | 32 | reference | 519,679 | 522,798 | +3,119 |
| relationship-null-grouped | Database.remove_many, SetNull.grouped | hylix | 32 | reference | 1,033,942 | 1,049,306 | +15,364 |
| relationship-null-grouped | Database.remove_many, SetNull.grouped | minima | 32 | reference | 862,045 | 874,989 | +12,944 |
| relationship-null-grouped | Database.remove_many, SetNull.grouped | nyxus | 32 | reference | 533,589 | 547,508 | +13,919 |
| relationship-restrict | Database.remove_with_effects, Foreign.restrict | hylix | 32 | flat | 695,173 | 774,999 | +79,826 |
| relationship-restrict | Database.remove_with_effects, Foreign.restrict | minima | 32 | reference | 508,720 | 509,222 | +502 |
| relationship-restrict | Database.remove_with_effects, Foreign.restrict | nyxus | 32 | reference | 507,463 | 508,124 | +661 |
| remove-effects-existing | Database.remove_with_effects | hylix | 32 | reference | 983,351 | 994,594 | +11,243 |
| remove-effects-existing | Database.remove_with_effects | hylix | 1024 | flat | 2,003,836 | 2,077,047 | +73,211 |
| remove-effects-existing | Database.remove_with_effects | minima | 32 | flat | 670,454 | 680,650 | +10,196 |
| remove-effects-existing | Database.remove_with_effects | minima | 1024 | flat | 1,233,749 | 1,244,313 | +10,564 |
| remove-effects-existing | Database.remove_with_effects | nyxus | 32 | reference | 428,266 | 519,433 | +91,167 |
| remove-effects-existing | Database.remove_with_effects | nyxus | 1024 | reference | 1,071,561 | 1,162,976 | +91,415 |
| remove-effects-missing | Database.remove_with_effects | hylix | 32 | reference | 590,299 | 590,632 | +333 |
| remove-effects-missing | Database.remove_with_effects | minima | 32 | reference | 422,735 | 423,182 | +447 |
| remove-effects-missing | Database.remove_with_effects | nyxus | 32 | reference | 422,711 | 423,096 | +385 |
| remove-effects-missing-tiny-byte-budget | Database.remove_with_effects | hylix | 32 | reference | 590,125 | 590,491 | +366 |
| remove-effects-missing-tiny-byte-budget | Database.remove_with_effects | minima | 32 | reference | 422,659 | 423,041 | +382 |
| remove-effects-missing-tiny-byte-budget | Database.remove_with_effects | nyxus | 32 | reference | 422,570 | 422,955 | +385 |
| remove-effects-present-tiny-byte-budget | Database.remove_with_effects | hylix | 32 | reference | 590,039 | 590,515 | +476 |
| remove-effects-present-tiny-byte-budget | Database.remove_with_effects | minima | 32 | reference | 502,591 | 503,000 | +409 |
| remove-effects-present-tiny-byte-budget | Database.remove_with_effects | nyxus | 32 | reference | 422,030 | 422,562 | +532 |
| remove-existing | Database.remove | hylix | 32 | reference | 983,351 | 994,734 | +11,383 |
| remove-existing | Database.remove | hylix | 1024 | flat | 2,003,836 | 2,077,187 | +73,351 |
| remove-existing | Database.remove | minima | 32 | flat | 670,454 | 680,790 | +10,336 |
| remove-existing | Database.remove | minima | 1024 | flat | 1,233,749 | 1,244,453 | +10,704 |
| remove-existing | Database.remove | nyxus | 32 | reference | 428,266 | 519,573 | +91,307 |
| remove-existing | Database.remove | nyxus | 1024 | reference | 1,071,561 | 1,163,116 | +91,555 |
| remove-many-duplicates | Database.remove_many | hylix | 32 | reference | 1,149,142 | 1,156,045 | +6,903 |
| remove-many-duplicates | Database.remove_many | minima | 32 | flat | 1,011,847 | 1,016,335 | +4,488 |
| remove-many-duplicates | Database.remove_many | nyxus | 32 | flat | 846,984 | 854,618 | +7,634 |
| remove-many-missing | Database.remove_many | hylix | 32 | reference | 676,030 | 676,286 | +256 |
| remove-many-missing | Database.remove_many | minima | 32 | reference | 508,984 | 509,088 | +104 |
| remove-many-missing | Database.remove_many | nyxus | 32 | reference | 508,836 | 509,066 | +230 |
| remove-many-two | Database.remove_many | hylix | 32 | reference | 1,148,846 | 1,155,743 | +6,897 |
| remove-many-two | Database.remove_many | minima | 32 | flat | 1,011,551 | 1,016,037 | +4,486 |
| remove-many-two | Database.remove_many | nyxus | 32 | flat | 846,688 | 854,316 | +7,628 |
| remove-missing | Database.remove | hylix | 32 | reference | 590,299 | 590,650 | +351 |
| remove-missing | Database.remove | minima | 32 | reference | 422,735 | 423,200 | +465 |
| remove-missing | Database.remove | nyxus | 32 | reference | 422,711 | 423,114 | +403 |
| remove-missing-tiny-byte-budget | Database.remove | hylix | 32 | reference | 590,125 | 590,509 | +384 |
| remove-missing-tiny-byte-budget | Database.remove | minima | 32 | reference | 422,659 | 423,059 | +400 |
| remove-missing-tiny-byte-budget | Database.remove | nyxus | 32 | reference | 422,570 | 422,973 | +403 |
| remove-present-tiny-byte-budget | Database.remove | hylix | 32 | reference | 590,039 | 590,533 | +494 |
| remove-present-tiny-byte-budget | Database.remove | minima | 32 | reference | 502,591 | 503,018 | +427 |
| remove-present-tiny-byte-budget | Database.remove | nyxus | 32 | reference | 422,030 | 422,580 | +550 |
| replace-all-indexes | Database.replace | hylix | 32 | reference | 940,381 | 1,102,988 | +162,607 |
| replace-all-indexes | Database.replace | minima | 32 | reference | 674,647 | 674,917 | +270 |
| replace-all-indexes | Database.replace | nyxus | 32 | reference | 512,108 | 513,384 | +1,276 |
| replace-batch-0 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 342,695 | 422,827 | +80,132 |
| replace-batch-0 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 261,984 | 261,832 | -152 |
| replace-batch-0 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 261,992 | 261,840 | -152 |
| replace-batch-1 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 947,875 | 1,110,502 | +162,627 |
| replace-batch-1 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,008,529 | 1,008,800 | +271 |
| replace-batch-1 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 845,926 | 847,244 | +1,318 |
| replace-batch-100 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | flat | 13,527,134 | 14,381,354 | +854,220 |
| replace-batch-100 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 3,234,147 | 3,262,795 | +28,648 |
| replace-batch-100 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | flat | 2,791,992 | 2,931,877 | +139,885 |
| replace-batch-16 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 2,767,154 | 2,968,331 | +201,177 |
| replace-batch-16 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,344,800 | 1,348,354 | +3,554 |
| replace-batch-16 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | flat | 1,139,990 | 1,161,424 | +21,434 |
| replace-batch-failure-0 | Database.replace_many | hylix | 32 | reference | 909,057 | 747,795 | -161,262 |
| replace-batch-failure-0 | Database.replace_many | minima | 32 | reference | 579,594 | 579,722 | +128 |
| replace-batch-failure-0 | Database.replace_many | nyxus | 32 | reference | 579,795 | 579,958 | +163 |
| replace-batch-failure-15 | Database.replace_many | hylix | 32 | reference | 2,641,857 | 2,841,354 | +199,497 |
| replace-batch-failure-15 | Database.replace_many | minima | 32 | reference | 1,328,293 | 1,331,642 | +3,349 |
| replace-batch-failure-15 | Database.replace_many | nyxus | 32 | flat | 1,126,265 | 1,146,433 | +20,168 |
| replace-batch-failure-7 | Database.replace_many | hylix | 32 | reference | 1,747,458 | 1,926,320 | +178,862 |
| replace-batch-failure-7 | Database.replace_many | minima | 32 | reference | 1,182,418 | 1,183,953 | +1,535 |
| replace-batch-failure-7 | Database.replace_many | nyxus | 32 | flat | 1,002,926 | 1,012,427 | +9,501 |
| replace-batch-suffix | Database.replace_many | hylix | 32 | reference | 1,744,314 | 1,922,361 | +178,047 |
| replace-batch-suffix | Database.replace_many | minima | 32 | reference | 1,181,087 | 1,182,593 | +1,506 |
| replace-batch-suffix | Database.replace_many | nyxus | 32 | flat | 1,001,630 | 1,011,056 | +9,426 |
| replace-invalid | Database.replace | hylix | 32 | reference | 835,355 | 674,141 | -161,214 |
| replace-invalid | Database.replace | minima | 32 | reference | 505,912 | 505,783 | -129 |
| replace-invalid | Database.replace | nyxus | 32 | reference | 504,712 | 504,699 | -13 |
| replace-missing | Database.replace | hylix | 32 | reference | 834,401 | 673,105 | -161,296 |
| replace-missing | Database.replace | minima | 32 | reference | 504,901 | 504,978 | +77 |
| replace-missing | Database.replace | nyxus | 32 | reference | 505,142 | 505,216 | +74 |
| replace-same | Database.replace | hylix | 32 | reference | 840,685 | 1,003,153 | +162,468 |
| replace-same | Database.replace | minima | 32 | reference | 667,790 | 667,910 | +120 |
| replace-same | Database.replace | nyxus | 32 | reference | 505,225 | 506,377 | +1,152 |
| replace-score-only | Database.replace | hylix | 32 | reference | 869,980 | 1,032,487 | +162,507 |
| replace-score-only | Database.replace | hylix | 1024 | reference | 1,838,465 | 2,000,972 | +162,507 |
| replace-score-only | Database.replace | minima | 32 | reference | 669,260 | 669,415 | +155 |
| replace-score-only | Database.replace | minima | 1024 | reference | 1,149,812 | 1,150,083 | +271 |
| replace-score-only | Database.replace | nyxus | 32 | reference | 506,695 | 507,882 | +1,187 |
| replace-score-only | Database.replace | nyxus | 1024 | reference | 987,247 | 988,550 | +1,303 |
| replace-sparse-absence | Database.replace | hylix | 32 | reference | 843,744 | 1,005,786 | +162,042 |
| replace-sparse-absence | Database.replace | minima | 32 | reference | 667,992 | 667,850 | -142 |
| replace-sparse-absence | Database.replace | nyxus | 32 | reference | 505,418 | 506,134 | +716 |
| replace-sparse-presence | Database.replace | hylix | 32 | reference | 848,569 | 1,010,586 | +162,017 |
| replace-sparse-presence | Database.replace | minima | 32 | reference | 668,190 | 668,086 | -104 |
| replace-sparse-presence | Database.replace | nyxus | 32 | reference | 505,603 | 506,382 | +779 |
| replace-unique-refusal | Database.replace | hylix | 32 | reference | 840,839 | 688,281 | -152,558 |
| replace-unique-refusal | Database.replace | minima | 32 | reference | 508,175 | 511,583 | +3,408 |
| replace-unique-refusal | Database.replace | nyxus | 32 | reference | 506,971 | 510,211 | +3,240 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 685,418 | 673,742 | -11,676 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | hylix | 1024 | flat | 4,402,289 | 4,095,585 | -306,704 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 650,892 | 639,998 | -10,894 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | minima | 1024 | reference | 3,123,725 | 2,772,575 | -351,150 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 430,920 | 433,406 | +2,486 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 1024 | reference | 1,129,555 | 1,203,465 | +73,910 |
| rows-bounded | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 623,763 | 620,489 | -3,274 |
| rows-bounded | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 600,556 | 598,233 | -2,323 |
| rows-bounded | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 427,309 | 427,991 | +682 |
| rows-empty | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 935,013 | 934,029 | -984 |
| rows-empty | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 423,183 | 423,278 | +95 |
| rows-empty | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 423,031 | 423,214 | +183 |
| rows-filter | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 626,062 | 621,919 | -4,143 |
| rows-filter | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 606,352 | 603,261 | -3,091 |
| rows-filter | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 427,588 | 428,680 | +1,092 |
| rows-hint-exhausted | TableRead.rows, Iterator.size_hint | hylix | 32 | reference | 936,454 | 935,494 | -960 |
| rows-hint-exhausted | TableRead.rows, Iterator.size_hint | minima | 32 | reference | 504,632 | 504,741 | +109 |
| rows-hint-exhausted | TableRead.rows, Iterator.size_hint | nyxus | 32 | reference | 505,622 | 505,819 | +197 |
| rows-hint-filter | TableRead.rows, Iterator.size_hint | hylix | 32 | reference | 606,164 | 604,514 | -1,650 |
| rows-hint-filter | TableRead.rows, Iterator.size_hint | minima | 32 | reference | 590,187 | 589,667 | -520 |
| rows-hint-filter | TableRead.rows, Iterator.size_hint | nyxus | 32 | reference | 507,517 | 507,876 | +359 |
| rows-hint-initial | TableRead.rows, Iterator.size_hint | hylix | 32 | reference | 591,741 | 598,771 | +7,030 |
| rows-hint-initial | TableRead.rows, Iterator.size_hint | minima | 32 | reference | 504,266 | 504,907 | +641 |
| rows-hint-initial | TableRead.rows, Iterator.size_hint | nyxus | 32 | reference | 505,415 | 506,028 | +613 |
| rows-hint-partial | TableRead.rows, Iterator.size_hint | hylix | 32 | reference | 605,786 | 604,098 | -1,688 |
| rows-hint-partial | TableRead.rows, Iterator.size_hint | minima | 32 | reference | 589,803 | 589,249 | -554 |
| rows-hint-partial | TableRead.rows, Iterator.size_hint | nyxus | 32 | reference | 507,135 | 507,462 | +327 |
| rows-mapper-first | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 600,367 | 599,139 | -1,228 |
| rows-mapper-first | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 504,840 | 504,733 | -107 |
| rows-mapper-first | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 422,904 | 423,266 | +362 |
| rows-mapper-third | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 605,671 | 603,765 | -1,906 |
| rows-mapper-third | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 588,996 | 588,203 | -793 |
| rows-mapper-third | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 423,322 | 423,828 | +506 |
| rows-prefix | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 606,720 | 604,725 | -1,995 |
| rows-prefix | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 590,029 | 589,169 | -860 |
| rows-prefix | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 424,358 | 424,786 | +428 |
| rows-zero | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 589,526 | 589,325 | -201 |
| rows-zero | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 422,614 | 423,023 | +409 |
| rows-zero | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 422,621 | 423,007 | +386 |
| scan-keys-after | TableRead.scan_keys | hylix | 32 | reference | 614,722 | 616,871 | +2,149 |
| scan-keys-after | TableRead.scan_keys | minima | 32 | reference | 425,463 | 507,887 | +82,424 |
| scan-keys-after | TableRead.scan_keys | nyxus | 32 | reference | 425,470 | 508,029 | +82,559 |
| scan-keys-all | TableRead.scan_keys | hylix | 32 | reference | 620,573 | 623,509 | +2,936 |
| scan-keys-all | TableRead.scan_keys | hylix | 1024 | reference | 707,267 | 710,123 | +2,856 |
| scan-keys-all | TableRead.scan_keys | minima | 32 | reference | 424,590 | 507,052 | +82,462 |
| scan-keys-all | TableRead.scan_keys | minima | 1024 | reference | 584,660 | 667,122 | +82,462 |
| scan-keys-all | TableRead.scan_keys | nyxus | 32 | reference | 424,597 | 507,078 | +82,481 |
| scan-keys-all | TableRead.scan_keys | nyxus | 1024 | reference | 664,667 | 747,148 | +82,481 |
| scan-keys-bad-kind | TableRead.scan_keys | hylix | 32 | reference | 588,525 | 591,528 | +3,003 |
| scan-keys-bad-kind | TableRead.scan_keys | minima | 32 | reference | 422,243 | 505,252 | +83,009 |
| scan-keys-bad-kind | TableRead.scan_keys | nyxus | 32 | reference | 422,248 | 505,249 | +83,001 |
| scan-keys-bounded | TableRead.scan_keys | hylix | 32 | reference | 617,755 | 621,857 | +4,102 |
| scan-keys-bounded | TableRead.scan_keys | minima | 32 | reference | 424,709 | 508,030 | +83,321 |
| scan-keys-bounded | TableRead.scan_keys | nyxus | 32 | reference | 424,716 | 507,934 | +83,218 |
| scan-keys-empty | TableRead.scan_keys | hylix | 32 | reference | 933,166 | 936,451 | +3,285 |
| scan-keys-empty | TableRead.scan_keys | minima | 32 | reference | 422,671 | 505,682 | +83,011 |
| scan-keys-empty | TableRead.scan_keys | nyxus | 32 | reference | 422,678 | 505,674 | +82,996 |
| scan-keys-reversed | TableRead.scan_keys | hylix | 32 | reference | 588,847 | 591,888 | +3,041 |
| scan-keys-reversed | TableRead.scan_keys | minima | 32 | reference | 422,571 | 505,620 | +83,049 |
| scan-keys-reversed | TableRead.scan_keys | nyxus | 32 | reference | 422,578 | 505,612 | +83,034 |
| scan-keys-zero | TableRead.scan_keys | hylix | 32 | reference | 588,826 | 589,319 | +493 |
| scan-keys-zero | TableRead.scan_keys | minima | 32 | reference | 422,542 | 423,049 | +507 |
| scan-keys-zero | TableRead.scan_keys | nyxus | 32 | reference | 422,549 | 423,041 | +492 |
| table-contains-hit | TableRead.contains_key | hylix | 32 | reference | 590,601 | 591,037 | +436 |
| table-contains-hit | TableRead.contains_key | hylix | 1024 | reference | 674,024 | 674,462 | +438 |
| table-contains-hit | TableRead.contains_key | minima | 32 | reference | 503,187 | 503,526 | +339 |
| table-contains-hit | TableRead.contains_key | minima | 1024 | reference | 583,303 | 583,642 | +339 |
| table-contains-hit | TableRead.contains_key | nyxus | 32 | reference | 422,658 | 423,069 | +411 |
| table-contains-hit | TableRead.contains_key | nyxus | 1024 | reference | 502,776 | 503,187 | +411 |
| table-contains-miss | TableRead.contains_key | hylix | 32 | reference | 590,687 | 591,123 | +436 |
| table-contains-miss | TableRead.contains_key | minima | 32 | reference | 423,255 | 423,677 | +422 |
| table-contains-miss | TableRead.contains_key | nyxus | 32 | reference | 423,161 | 423,572 | +411 |
| table-with-row-hit | TableRead.with_row | hylix | 32 | reference | 592,401 | 592,814 | +413 |
| table-with-row-hit | TableRead.with_row | hylix | 1024 | reference | 675,840 | 676,253 | +413 |
| table-with-row-hit | TableRead.with_row | minima | 32 | reference | 504,762 | 505,219 | +457 |
| table-with-row-hit | TableRead.with_row | minima | 1024 | reference | 584,878 | 585,335 | +457 |
| table-with-row-hit | TableRead.with_row | nyxus | 32 | reference | 423,404 | 423,828 | +424 |
| table-with-row-hit | TableRead.with_row | nyxus | 1024 | reference | 503,526 | 503,950 | +424 |
| table-with-row-miss | TableRead.with_row | hylix | 32 | reference | 591,537 | 591,962 | +425 |
| table-with-row-miss | TableRead.with_row | minima | 32 | reference | 423,967 | 424,406 | +439 |
| table-with-row-miss | TableRead.with_row | nyxus | 32 | reference | 423,990 | 424,414 | +424 |
| text-empty | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | hylix | 32 | reference | 342,545 | 342,494 | -51 |
| text-empty | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | minima | 32 | reference | 261,864 | 261,801 | -63 |
| text-empty | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | nyxus | 32 | reference | 261,860 | 261,809 | -51 |
| text-overlength | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | hylix | 32 | reference | 344,487 | 344,525 | +38 |
| text-overlength | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | minima | 32 | reference | 342,666 | 342,687 | +21 |
| text-overlength | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | nyxus | 32 | reference | 343,802 | 343,840 | +38 |
| text-utf8-full | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | hylix | 32 | reference | 426,302 | 426,251 | -51 |
| text-utf8-full | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | minima | 32 | reference | 425,388 | 425,325 | -63 |
| text-utf8-full | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | nyxus | 32 | reference | 425,617 | 425,566 | -51 |
| text-valid | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | hylix | 32 | reference | 345,596 | 345,545 | -51 |
| text-valid | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | minima | 32 | reference | 344,682 | 344,619 | -63 |
| text-valid | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | nyxus | 32 | reference | 344,911 | 344,860 | -51 |
| update-all-indexes | Database.update_with | hylix | 32 | reference | 940,359 | 1,102,673 | +162,314 |
| update-all-indexes | Database.update_with | minima | 32 | reference | 674,625 | 674,998 | +373 |
| update-all-indexes | Database.update_with | nyxus | 32 | reference | 512,054 | 513,391 | +1,337 |
| update-factory-refusal | Database.update_with | hylix | 32 | reference | 835,057 | 673,173 | -161,884 |
| update-factory-refusal | Database.update_with | minima | 32 | reference | 505,636 | 505,555 | -81 |
| update-factory-refusal | Database.update_with | nyxus | 32 | reference | 504,404 | 504,453 | +49 |
| update-invalid | Database.update_with | hylix | 32 | reference | 835,333 | 673,842 | -161,491 |
| update-invalid | Database.update_with | minima | 32 | reference | 505,890 | 505,767 | -123 |
| update-invalid | Database.update_with | nyxus | 32 | reference | 504,658 | 504,663 | +5 |
| update-missing | Database.update_with | hylix | 32 | reference | 834,180 | 672,300 | -161,880 |
| update-missing | Database.update_with | minima | 32 | reference | 504,722 | 504,778 | +56 |
| update-missing | Database.update_with | nyxus | 32 | reference | 504,963 | 505,016 | +53 |
| update-same | Database.update_with | hylix | 32 | reference | 840,663 | 1,002,838 | +162,175 |
| update-same | Database.update_with | minima | 32 | reference | 667,768 | 667,991 | +223 |
| update-same | Database.update_with | nyxus | 32 | reference | 505,171 | 506,384 | +1,213 |
| update-score-only | Database.update_with | hylix | 32 | reference | 869,958 | 1,032,172 | +162,214 |
| update-score-only | Database.update_with | hylix | 1024 | reference | 1,838,443 | 2,000,657 | +162,214 |
| update-score-only | Database.update_with | minima | 32 | reference | 669,238 | 669,496 | +258 |
| update-score-only | Database.update_with | minima | 1024 | reference | 1,149,790 | 1,150,164 | +374 |
| update-score-only | Database.update_with | nyxus | 32 | reference | 506,641 | 507,889 | +1,248 |
| update-score-only | Database.update_with | nyxus | 1024 | reference | 987,193 | 988,557 | +1,364 |
| upsert-all-indexes | Database.upsert | hylix | 32 | reference | 940,372 | 1,102,994 | +162,622 |
| upsert-all-indexes | Database.upsert | minima | 32 | reference | 674,642 | 674,934 | +292 |
| upsert-all-indexes | Database.upsert | nyxus | 32 | reference | 512,103 | 513,416 | +1,313 |
| upsert-batch-0 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 342,695 | 422,827 | +80,132 |
| upsert-batch-0 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 261,984 | 261,832 | -152 |
| upsert-batch-0 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 261,992 | 261,840 | -152 |
| upsert-batch-1 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 907,103 | 1,069,695 | +162,592 |
| upsert-batch-1 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,004,350 | 1,005,624 | +1,274 |
| upsert-batch-1 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 845,167 | 846,477 | +1,310 |
| upsert-batch-100 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | flat | 9,171,360 | 9,588,247 | +416,887 |
| upsert-batch-100 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 3,074,496 | 3,204,001 | +129,505 |
| upsert-batch-100 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | flat | 2,822,637 | 3,339,541 | +516,904 |
| upsert-batch-16 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | flat | 2,015,496 | 2,228,797 | +213,301 |
| upsert-batch-16 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,279,137 | 1,295,390 | +16,253 |
| upsert-batch-16 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 1,105,359 | 1,124,085 | +18,726 |
| upsert-batch-failure-0 | Database.upsert_many | hylix | 32 | reference | 909,494 | 748,328 | -161,166 |
| upsert-batch-failure-0 | Database.upsert_many | minima | 32 | reference | 580,091 | 580,031 | -60 |
| upsert-batch-failure-0 | Database.upsert_many | nyxus | 32 | reference | 578,851 | 578,934 | +83 |
| upsert-batch-failure-15 | Database.upsert_many | hylix | 32 | reference | 2,641,514 | 2,841,212 | +199,698 |
| upsert-batch-failure-15 | Database.upsert_many | minima | 32 | reference | 1,328,721 | 1,331,908 | +3,187 |
| upsert-batch-failure-15 | Database.upsert_many | nyxus | 32 | flat | 1,125,252 | 1,145,415 | +20,163 |
| upsert-batch-failure-7 | Database.upsert_many | hylix | 32 | reference | 1,747,304 | 1,926,311 | +179,007 |
| upsert-batch-failure-7 | Database.upsert_many | minima | 32 | reference | 1,182,935 | 1,184,268 | +1,333 |
| upsert-batch-failure-7 | Database.upsert_many | nyxus | 32 | flat | 1,002,002 | 1,011,458 | +9,456 |
| upsert-batch-suffix | Database.upsert_many | hylix | 32 | flat | 1,381,067 | 1,561,167 | +180,100 |
| upsert-batch-suffix | Database.upsert_many | minima | 32 | reference | 1,147,608 | 1,154,474 | +6,866 |
| upsert-batch-suffix | Database.upsert_many | nyxus | 32 | reference | 981,661 | 989,736 | +8,075 |
| upsert-invalid | Database.upsert | hylix | 32 | reference | 835,346 | 674,134 | -161,212 |
| upsert-invalid | Database.upsert | minima | 32 | reference | 505,907 | 505,791 | -116 |
| upsert-invalid | Database.upsert | nyxus | 32 | reference | 504,707 | 504,705 | -2 |
| upsert-missing | Database.upsert | hylix | 32 | reference | 905,333 | 1,067,920 | +162,587 |
| upsert-missing | Database.upsert | minima | 32 | reference | 998,504 | 999,796 | +1,292 |
| upsert-missing | Database.upsert | nyxus | 32 | reference | 839,385 | 840,685 | +1,300 |
| upsert-same | Database.upsert | hylix | 32 | reference | 840,676 | 1,003,159 | +162,483 |
| upsert-same | Database.upsert | minima | 32 | reference | 667,785 | 667,927 | +142 |
| upsert-same | Database.upsert | nyxus | 32 | reference | 505,220 | 506,409 | +1,189 |
| upsert-score-only | Database.upsert | hylix | 32 | reference | 869,971 | 1,032,493 | +162,522 |
| upsert-score-only | Database.upsert | hylix | 1024 | reference | 1,838,456 | 2,000,978 | +162,522 |
| upsert-score-only | Database.upsert | minima | 32 | reference | 669,255 | 669,432 | +177 |
| upsert-score-only | Database.upsert | minima | 1024 | reference | 1,149,807 | 1,150,100 | +293 |
| upsert-score-only | Database.upsert | nyxus | 32 | reference | 506,690 | 507,914 | +1,224 |
| upsert-score-only | Database.upsert | nyxus | 1024 | reference | 987,242 | 988,590 | +1,348 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 685,030 | 659,218 | -25,812 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 1024 | flat | 4,389,997 | 3,642,597 | -747,400 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 650,504 | 633,728 | -16,776 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 1024 | reference | 3,111,433 | 2,577,259 | -534,174 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 430,564 | 427,831 | -2,733 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 1024 | reference | 1,118,287 | 1,029,676 | -88,611 |
| visit-bounded | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 623,675 | 617,014 | -6,661 |
| visit-bounded | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 600,468 | 596,719 | -3,749 |
| visit-bounded | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 427,228 | 426,647 | -581 |
| visit-empty | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 935,009 | 933,647 | -1,362 |
| visit-empty | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 423,179 | 423,119 | -60 |
| visit-empty | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 423,027 | 423,078 | +51 |
| visit-filter | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 657,439 | 641,131 | -16,308 |
| visit-filter | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 628,611 | 618,267 | -10,344 |
| visit-filter | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 431,169 | 429,696 | -1,473 |
| visit-mapper-first | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 600,363 | 598,529 | -1,834 |
| visit-mapper-first | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 504,836 | 504,547 | -289 |
| visit-mapper-first | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 422,900 | 423,076 | +176 |
| visit-mapper-third | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 605,643 | 602,281 | -3,362 |
| visit-mapper-third | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 588,968 | 587,639 | -1,329 |
| visit-mapper-third | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 423,296 | 423,302 | +6 |
| visit-prefix | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 619,271 | 612,001 | -7,270 |
| visit-prefix | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 600,412 | 596,399 | -4,013 |
| visit-prefix | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 425,406 | 424,894 | -512 |
| visit-zero | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 589,528 | 589,228 | -300 |
| visit-zero | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 422,620 | 422,957 | +337 |
| visit-zero | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 422,627 | 422,949 | +322 |

The reference is selected per measured point by executed instructions, including page charges. Upgrade management/compilation debits are excluded from that column and shown separately below. The selected layout need not minimize compilation or total debit. Gaps include validation, ownership/layout and coordination; they are not all generic-dispatch cost.

### Upgrade execution and management debits

All instruction columns below retain the same selected direct layout. Management is total execution debit minus finished replicated execution, not a second addition of page costs. Cold/warm compilation differs; totals are observed charges, not a migration-scaling estimate.

| Case | Engine | N | Direct executed | Direct management | Direct total | Ashroot executed | Ashroot management | Ashroot total |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| migration-12 | hylix | 32 | 19,776,398 | 3,695,150,000 | 3,714,926,398 | 43,459,892 | 9,471,248,000 | 9,514,707,892 |
| migration-12 | nyxus | 32 | 35,097,946 | 3,624,938,000 | 3,660,035,946 | 125,277,261 | 9,412,718,000 | 9,537,995,261 |
| migration-20 | hylix | 32 | 20,822,135 | 56,751,500 | 77,573,635 | 42,906,217 | 114,512,480 | 157,418,697 |
| migration-20 | hylix | 1024 | 91,428,302 | 56,751,500 | 148,179,802 | 114,566,255 | 114,512,480 | 229,078,735 |
| migration-20 | minima | 32 | 41,071,887 | 3,673,598,000 | 3,714,669,887 | 166,678,510 | 9,577,160,000 | 9,743,838,510 |
| migration-20 | minima | 1024 | 76,652,105 | 56,535,980 | 133,188,085 | 201,873,507 | 115,571,600 | 317,445,107 |
| migration-20 | nyxus | 32 | 35,495,972 | 56,049,380 | 91,545,352 | 125,404,036 | 113,927,180 | 239,331,216 |
| migration-20 | nyxus | 1024 | 69,356,241 | 56,049,380 | 125,405,621 | 159,555,092 | 113,927,180 | 273,482,272 |
| migration-21 | hylix | 32 | 19,553,146 | 56,751,500 | 76,304,646 | 44,056,760 | 114,512,480 | 158,569,240 |
| migration-21 | hylix | 1024 | 28,271,098 | 56,751,500 | 85,022,598 | 142,924,543 | 114,512,480 | 257,437,023 |
| migration-21 | minima | 32 | 40,848,542 | 56,535,980 | 97,384,522 | 166,735,630 | 115,571,600 | 282,307,230 |
| migration-21 | minima | 1024 | 45,886,151 | 56,535,980 | 102,422,131 | 192,337,586 | 115,571,600 | 307,909,186 |
| migration-21 | nyxus | 32 | 35,103,175 | 56,049,380 | 91,152,555 | 125,267,978 | 113,927,180 | 239,195,158 |
| migration-21 | nyxus | 1024 | 38,503,513 | 56,049,380 | 94,552,893 | 148,814,238 | 113,927,180 | 262,741,418 |
| migration-22 | hylix | 32 | 19,553,146 | 56,751,500 | 76,304,646 | 43,234,256 | 114,512,480 | 157,746,736 |
| migration-22 | hylix | 1024 | 28,271,098 | 56,751,500 | 85,022,598 | 121,697,474 | 114,512,480 | 236,209,954 |
| migration-22 | minima | 32 | 40,848,670 | 56,535,980 | 97,384,650 | 166,735,848 | 115,571,600 | 282,307,448 |
| migration-22 | minima | 1024 | 45,890,247 | 56,535,980 | 102,426,227 | 192,345,740 | 115,571,600 | 307,917,340 |
| migration-22 | nyxus | 32 | 35,103,303 | 56,049,380 | 91,152,683 | 125,281,722 | 113,927,180 | 239,208,902 |
| migration-22 | nyxus | 1024 | 38,507,609 | 56,049,380 | 94,556,989 | 147,840,655 | 113,927,180 | 261,767,835 |
| migration-23 | hylix | 32 | 19,398,677 | 56,751,500 | 76,150,177 | 41,539,021 | 114,512,480 | 156,051,501 |
| migration-23 | minima | 32 | 40,508,477 | 56,535,980 | 97,044,457 | 166,117,843 | 115,571,600 | 281,689,443 |
| migration-23 | nyxus | 32 | 35,060,499 | 56,049,380 | 91,109,879 | 124,965,800 | 113,927,180 | 238,892,980 |
| migration-24 | hylix | 32 | 21,052,568 | 56,751,500 | 77,804,068 | 44,365,023 | 114,512,480 | 158,877,503 |
| migration-24 | hylix | 1024 | 96,002,255 | 56,751,500 | 152,753,755 | 160,995,130 | 114,512,480 | 275,507,610 |
| migration-24 | minima | 32 | 41,100,030 | 56,535,980 | 97,636,010 | 167,128,735 | 115,571,600 | 282,700,335 |
| migration-24 | minima | 1024 | 77,837,052 | 56,535,980 | 134,373,032 | 212,056,310 | 115,571,600 | 327,627,910 |
| migration-24 | nyxus | 32 | 35,505,301 | 56,049,380 | 91,554,681 | 125,493,086 | 113,927,180 | 239,420,266 |
| migration-24 | nyxus | 1024 | 70,399,726 | 56,049,380 | 126,449,106 | 165,363,308 | 113,927,180 | 279,290,488 |
| migration-26 | hylix | 32 | 20,000,513 | 56,751,500 | 76,752,013 | 42,151,681 | 114,512,480 | 156,664,161 |
| migration-26 | minima | 32 | 40,941,912 | 56,535,980 | 97,477,892 | 166,576,239 | 115,571,600 | 282,147,839 |
| migration-26 | nyxus | 32 | 35,300,040 | 56,049,380 | 91,349,420 | 125,216,052 | 113,927,180 | 239,143,232 |
| migration-bad-final-parent | hylix | 32 | 18,318,981 | 56,751,500 | 75,070,481 | 35,121,978 | 114,512,480 | 149,634,458 |
| migration-bad-final-parent | hylix | 1024 | 106,775,445 | 56,751,500 | 163,526,945 | 143,345,239 | 114,512,480 | 257,857,719 |
| migration-bad-final-parent | minima | 32 | 29,054,950 | 56,535,980 | 85,590,930 | 122,949,786 | 115,571,600 | 238,521,386 |
| migration-bad-final-parent | minima | 1024 | 72,744,007 | 56,535,980 | 129,279,987 | 165,323,832 | 115,571,600 | 280,895,432 |
| migration-bad-final-parent | nyxus | 32 | 25,221,727 | 56,049,380 | 81,271,107 | 93,126,328 | 113,927,180 | 207,053,508 |
| migration-bad-final-parent | nyxus | 1024 | 63,515,578 | 56,049,380 | 119,564,958 | 132,171,365 | 113,927,180 | 246,098,545 |
| migration-late-trap | hylix | 32 | 17,541,240 | 56,751,500 | 74,292,740 | 38,266,744 | 114,512,480 | 152,779,224 |
| migration-late-trap | hylix | 1024 | 26,259,192 | 56,751,500 | 83,010,692 | 137,134,527 | 114,512,480 | 251,647,007 |
| migration-late-trap | minima | 32 | 34,621,764 | 56,535,980 | 91,157,744 | 144,365,474 | 115,571,600 | 259,937,074 |
| migration-late-trap | minima | 1024 | 39,659,373 | 56,535,980 | 96,195,353 | 169,967,430 | 115,571,600 | 285,539,030 |
| migration-late-trap | nyxus | 32 | 29,763,042 | 56,049,380 | 85,812,422 | 108,508,627 | 113,927,180 | 222,435,807 |
| migration-late-trap | nyxus | 1024 | 33,163,380 | 56,049,380 | 89,212,760 | 132,054,887 | 113,927,180 | 245,982,067 |
| migration-mapper-refusal | hylix | 32 | 16,296,519 | 56,751,500 | 73,048,019 | 30,222,687 | 114,512,480 | 144,735,167 |
| migration-mapper-refusal | hylix | 1024 | 16,443,563 | 56,751,500 | 73,195,063 | 30,361,156 | 114,512,480 | 144,873,636 |
| migration-mapper-refusal | minima | 32 | 28,074,475 | 56,535,980 | 84,610,455 | 99,734,626 | 115,571,600 | 215,306,226 |
| migration-mapper-refusal | minima | 1024 | 29,209,001 | 56,535,980 | 85,744,981 | 100,869,874 | 115,571,600 | 216,441,474 |
| migration-mapper-refusal | nyxus | 32 | 24,711,120 | 56,049,380 | 80,760,500 | 74,972,013 | 113,927,180 | 188,899,193 |
| migration-mapper-refusal | nyxus | 1024 | 26,306,924 | 56,049,380 | 82,356,304 | 76,452,095 | 113,927,180 | 190,379,275 |

### Same-image prepared compositions

| API case | Prepared component | Engine | Image role | N | API minus component instructions |
| --- | --- | --- | --- | ---: | ---: |
| insert-table-0 | component-primary | nyxus | ashroot | 32 | +1,102 |
| insert-table-0 | component-primary | nyxus | ashroot | 1024 | +1,442 |
| insert-table-2 | component-composed-five | nyxus | ashroot | 32 | +1,856 |
| insert-table-2 | component-composed-five | nyxus | ashroot | 1024 | +2,196 |
| insert-four-minimum | component-composed-five | nyxus | ashroot | 32 | +1,856 |
| insert-table-0 | component-primary | nyxus | reference | 32 | +215 |
| insert-table-0 | component-primary | nyxus | reference | 1024 | +179 |
| insert-table-2 | component-composed-five | nyxus | reference | 32 | +536 |
| insert-table-2 | component-composed-five | nyxus | reference | 1024 | +536 |
| insert-four-minimum | component-composed-five | nyxus | reference | 32 | +536 |
| insert-table-0 | component-primary | nyxus | flat | 32 | +215 |
| insert-table-0 | component-primary | nyxus | flat | 1024 | +179 |
| insert-table-2 | component-composed-five | nyxus | flat | 32 | +536 |
| insert-table-2 | component-composed-five | nyxus | flat | 1024 | +536 |
| insert-four-minimum | component-composed-five | nyxus | flat | 32 | +536 |
| insert-table-0 | component-primary | hylix | ashroot | 32 | +164,748 |
| insert-table-0 | component-primary | hylix | ashroot | 1024 | +165,747 |
| insert-table-2 | component-composed-five | hylix | ashroot | 32 | +165,391 |
| insert-table-2 | component-composed-five | hylix | ashroot | 1024 | +242,962 |
| insert-four-minimum | component-composed-five | hylix | ashroot | 32 | +165,391 |
| insert-table-0 | component-primary | hylix | reference | 32 | +2,197 |
| insert-table-0 | component-primary | hylix | reference | 1024 | +3,196 |
| insert-table-2 | component-composed-five | hylix | reference | 32 | +2,295 |
| insert-table-2 | component-composed-five | hylix | reference | 1024 | +79,791 |
| insert-four-minimum | component-composed-five | hylix | reference | 32 | +2,295 |
| insert-table-0 | component-primary | hylix | flat | 32 | +26,278 |
| insert-table-0 | component-primary | hylix | flat | 1024 | +28,019 |
| insert-table-2 | component-composed-five | hylix | flat | 32 | +18,892 |
| insert-table-2 | component-composed-five | hylix | flat | 1024 | +26,884 |
| insert-four-minimum | component-composed-five | hylix | flat | 32 | +18,892 |
| insert-table-0 | component-primary | minima | ashroot | 32 | +1,726 |
| insert-table-0 | component-primary | minima | ashroot | 1024 | +2,514 |
| insert-table-2 | component-composed-five | minima | ashroot | 32 | +2,160 |
| insert-table-2 | component-composed-five | minima | ashroot | 1024 | +2,948 |
| insert-four-minimum | component-composed-five | minima | ashroot | 32 | +2,160 |
| insert-table-0 | component-primary | minima | reference | 32 | +133 |
| insert-table-0 | component-primary | minima | reference | 1024 | +169 |
| insert-table-2 | component-composed-five | minima | reference | 32 | +779 |
| insert-table-2 | component-composed-five | minima | reference | 1024 | +815 |
| insert-four-minimum | component-composed-five | minima | reference | 32 | +779 |
| insert-table-0 | component-primary | minima | flat | 32 | +133 |
| insert-table-0 | component-primary | minima | flat | 1024 | +169 |
| insert-table-2 | component-composed-five | minima | flat | 32 | +779 |
| insert-table-2 | component-composed-five | minima | flat | 1024 | +815 |
| insert-four-minimum | component-composed-five | minima | flat | 32 | +779 |

Components measure prepared structural work inside the same image; they are separate from the complete integrity reference. Individual primary and Set samples are never summed. The one-index composed control is unavailable.

Every measured point includes a logical cost contract in report.json. Exact row installations and per-step index-entry deltas are derived independently; traps and conditional guards receive no invented universal count.

## final

Coverage: PASS; 0 unrun/failed cells.

| Case | API | Engine | N | Best direct layout | Direct executed instructions | Ashroot executed instructions | Delta |
| --- | --- | --- | ---: | --- | ---: | ---: | ---: |
| atomic-explicit-trap | Database.atomic | hylix | 32 | flat | 983,897 | 1,074,096 | +90,199 |
| atomic-explicit-trap | Database.atomic | minima | 32 | reference | 1,105,483 | 1,037,827 | -67,656 |
| atomic-explicit-trap | Database.atomic | nyxus | 32 | reference | 865,054 | 877,643 | +12,589 |
| atomic-factory-trap | Database.atomic | hylix | 32 | reference | 908,690 | 1,004,669 | +95,979 |
| atomic-factory-trap | Database.atomic | minima | 32 | reference | 1,094,553 | 1,027,326 | -67,227 |
| atomic-factory-trap | Database.atomic | nyxus | 32 | reference | 855,206 | 867,938 | +12,732 |
| atomic-late-refusal | Database.atomic | hylix | 32 | flat | 928,877 | 1,010,569 | +81,692 |
| atomic-late-refusal | Database.atomic | minima | 32 | reference | 1,018,922 | 1,029,220 | +10,298 |
| atomic-late-refusal | Database.atomic | nyxus | 32 | reference | 859,124 | 869,291 | +10,167 |
| atomic-success | Database.atomic | hylix | 32 | reference | 1,060,605 | 1,146,488 | +85,883 |
| atomic-success | Database.atomic | minima | 32 | reference | 1,019,188 | 1,018,926 | -262 |
| atomic-success | Database.atomic | nyxus | 32 | reference | 858,974 | 859,263 | +289 |
| bind-full-world | Database.bind | hylix | 32 | flat | 342,485 | 2,179,544 | +1,837,059 |
| bind-full-world | Database.bind | minima | 32 | flat | 502,224 | 15,994,572 | +15,492,348 |
| bind-full-world | Database.bind | nyxus | 32 | flat | 261,782 | 11,713,469 | +11,451,687 |
| clear-all | Database.clear_all | hylix | 32 | flat | 1,093,715 | 1,186,777 | +93,062 |
| clear-all | Database.clear_all | hylix | 1024 | flat | 9,243,920 | 9,644,375 | +400,455 |
| clear-all | Database.clear_all | minima | 32 | flat | 962,279 | 896,475 | -65,804 |
| clear-all | Database.clear_all | minima | 1024 | flat | 2,260,272 | 2,194,246 | -66,026 |
| clear-all | Database.clear_all | nyxus | 32 | reference | 767,766 | 767,846 | +80 |
| clear-all | Database.clear_all | nyxus | 1024 | reference | 2,411,876 | 2,411,956 | +80 |
| clear-all-bound-bytes | Database.clear_all | hylix | 32 | flat | 691,870 | 750,803 | +58,933 |
| clear-all-bound-bytes | Database.clear_all | minima | 32 | reference | 505,201 | 425,294 | -79,907 |
| clear-all-bound-bytes | Database.clear_all | nyxus | 32 | reference | 425,399 | 425,501 | +102 |
| clear-all-bound-rows | Database.clear_all | hylix | 32 | flat | 691,929 | 750,862 | +58,933 |
| clear-all-bound-rows | Database.clear_all | minima | 32 | reference | 505,260 | 425,353 | -79,907 |
| clear-all-bound-rows | Database.clear_all | nyxus | 32 | reference | 425,458 | 425,560 | +102 |
| clear-all-empty | Database.clear_all | hylix | 32 | flat | 1,139,873 | 1,312,981 | +173,108 |
| clear-all-empty | Database.clear_all | minima | 32 | reference | 625,314 | 559,135 | -66,179 |
| clear-all-empty | Database.clear_all | nyxus | 32 | reference | 429,711 | 429,791 | +80 |
| clear-all-zero-bytes | Database.clear_all | hylix | 32 | reference | 342,340 | 502,591 | +160,251 |
| clear-all-zero-bytes | Database.clear_all | minima | 32 | reference | 261,643 | 421,883 | +160,240 |
| clear-all-zero-bytes | Database.clear_all | nyxus | 32 | reference | 261,637 | 421,888 | +160,251 |
| clear-all-zero-rows | Database.clear_all | hylix | 32 | reference | 342,402 | 502,652 | +160,250 |
| clear-all-zero-rows | Database.clear_all | minima | 32 | reference | 261,705 | 421,944 | +160,239 |
| clear-all-zero-rows | Database.clear_all | nyxus | 32 | reference | 261,699 | 421,949 | +160,250 |
| clear-table | Database.clear_table | hylix | 32 | reference | 965,229 | 1,045,715 | +80,486 |
| clear-table | Database.clear_table | hylix | 1024 | flat | 9,142,110 | 9,388,889 | +246,779 |
| clear-table | Database.clear_table | minima | 32 | flat | 841,517 | 843,069 | +1,552 |
| clear-table | Database.clear_table | minima | 1024 | flat | 2,139,510 | 2,140,840 | +1,330 |
| clear-table | Database.clear_table | nyxus | 32 | flat | 760,330 | 760,777 | +447 |
| clear-table | Database.clear_table | nyxus | 1024 | flat | 2,403,459 | 2,404,887 | +1,428 |
| clear-table-bound-bytes | Database.clear_table | hylix | 32 | reference | 830,331 | 588,399 | -241,932 |
| clear-table-bound-bytes | Database.clear_table | minima | 32 | reference | 421,943 | 422,142 | +199 |
| clear-table-bound-bytes | Database.clear_table | nyxus | 32 | reference | 421,935 | 422,153 | +218 |
| clear-table-bound-rows | Database.clear_table | hylix | 32 | reference | 830,390 | 588,465 | -241,925 |
| clear-table-bound-rows | Database.clear_table | minima | 32 | reference | 422,002 | 422,208 | +206 |
| clear-table-bound-rows | Database.clear_table | nyxus | 32 | reference | 421,994 | 422,219 | +225 |
| clear-table-empty | Database.clear_table | hylix | 32 | reference | 1,095,401 | 932,816 | -162,585 |
| clear-table-empty | Database.clear_table | minima | 32 | reference | 422,357 | 422,427 | +70 |
| clear-table-empty | Database.clear_table | nyxus | 32 | reference | 422,351 | 422,437 | +86 |
| clear-table-zero-bytes | Database.clear_table | hylix | 32 | reference | 342,408 | 588,399 | +245,991 |
| clear-table-zero-bytes | Database.clear_table | minima | 32 | reference | 261,713 | 422,142 | +160,429 |
| clear-table-zero-bytes | Database.clear_table | nyxus | 32 | reference | 261,705 | 422,153 | +160,448 |
| clear-table-zero-edges | Database.clear_table | hylix | 32 | reference | 342,435 | 588,570 | +246,135 |
| clear-table-zero-edges | Database.clear_table | minima | 32 | reference | 261,740 | 422,315 | +160,575 |
| clear-table-zero-edges | Database.clear_table | nyxus | 32 | reference | 261,732 | 422,324 | +160,592 |
| clear-table-zero-rows | Database.clear_table | hylix | 32 | reference | 342,460 | 588,465 | +246,005 |
| clear-table-zero-rows | Database.clear_table | minima | 32 | reference | 261,765 | 422,208 | +160,443 |
| clear-table-zero-rows | Database.clear_table | nyxus | 32 | reference | 261,757 | 422,219 | +160,462 |
| composite-range | IndexView.entries, Composite | hylix | 32 | reference | 609,963 | 614,934 | +4,971 |
| composite-range | IndexView.entries, Composite | minima | 32 | reference | 427,169 | 429,361 | +2,192 |
| composite-range | IndexView.entries, Composite | nyxus | 32 | reference | 426,530 | 429,359 | +2,829 |
| create-attach-bind | Database.create | hylix | 32 | flat | 1,272,542 | 7,482,311 | +6,209,769 |
| create-attach-bind | Database.create | minima | 32 | flat | 966,924 | 48,797,614 | +47,830,690 |
| create-attach-bind | Database.create | nyxus | 32 | flat | 831,509 | 35,549,040 | +34,717,531 |
| custom-query | TableRead.query, Definition.query | hylix | 32 | reference | 586,536 | 586,164 | -372 |
| custom-query | TableRead.query, Definition.query | minima | 32 | reference | 422,522 | 422,146 | -376 |
| custom-query | TableRead.query, Definition.query | nyxus | 32 | reference | 422,529 | 422,154 | -375 |
| db-contains-hit | Database.contains_key | hylix | 32 | reference | 590,601 | 590,764 | +163 |
| db-contains-hit | Database.contains_key | hylix | 1024 | reference | 674,024 | 674,189 | +165 |
| db-contains-hit | Database.contains_key | minima | 32 | reference | 503,187 | 503,364 | +177 |
| db-contains-hit | Database.contains_key | minima | 1024 | reference | 583,303 | 583,480 | +177 |
| db-contains-hit | Database.contains_key | nyxus | 32 | reference | 422,658 | 422,799 | +141 |
| db-contains-hit | Database.contains_key | nyxus | 1024 | reference | 502,776 | 502,911 | +135 |
| db-contains-miss | Database.contains_key | hylix | 32 | reference | 590,687 | 590,850 | +163 |
| db-contains-miss | Database.contains_key | minima | 32 | reference | 423,255 | 423,408 | +153 |
| db-contains-miss | Database.contains_key | nyxus | 32 | reference | 423,161 | 423,302 | +141 |
| db-with-row-hit | Database.with_row | hylix | 32 | reference | 592,401 | 592,523 | +122 |
| db-with-row-hit | Database.with_row | hylix | 1024 | reference | 675,840 | 675,962 | +122 |
| db-with-row-hit | Database.with_row | minima | 32 | reference | 504,762 | 504,910 | +148 |
| db-with-row-hit | Database.with_row | minima | 1024 | reference | 584,878 | 585,026 | +148 |
| db-with-row-hit | Database.with_row | nyxus | 32 | reference | 423,404 | 423,562 | +158 |
| db-with-row-hit | Database.with_row | nyxus | 1024 | reference | 503,526 | 503,684 | +158 |
| db-with-row-miss | Database.with_row | hylix | 32 | reference | 591,537 | 591,671 | +134 |
| db-with-row-miss | Database.with_row | minima | 32 | reference | 423,967 | 424,133 | +166 |
| db-with-row-miss | Database.with_row | nyxus | 32 | reference | 423,990 | 424,148 | +158 |
| descending-tie-order | TableRead.index_rows, Descending | hylix | 32 | reference | 600,727 | 603,844 | +3,117 |
| descending-tie-order | TableRead.index_rows, Descending | minima | 32 | reference | 589,644 | 591,565 | +1,921 |
| descending-tie-order | TableRead.index_rows, Descending | nyxus | 32 | reference | 425,408 | 427,119 | +1,711 |
| empty-nonempty | TableRead.is_empty | hylix | 32 | reference | 588,824 | 589,231 | +407 |
| empty-nonempty | TableRead.is_empty | hylix | 1024 | reference | 588,522 | 588,929 | +407 |
| empty-nonempty | TableRead.is_empty | minima | 32 | reference | 422,540 | 422,960 | +420 |
| empty-nonempty | TableRead.is_empty | minima | 1024 | reference | 422,540 | 422,960 | +420 |
| empty-nonempty | TableRead.is_empty | nyxus | 32 | reference | 422,547 | 422,952 | +405 |
| empty-nonempty | TableRead.is_empty | nyxus | 1024 | reference | 422,547 | 422,952 | +405 |
| empty-zero | TableRead.is_empty | hylix | 32 | reference | 932,957 | 933,364 | +407 |
| empty-zero | TableRead.is_empty | minima | 32 | reference | 422,540 | 422,960 | +420 |
| empty-zero | TableRead.is_empty | nyxus | 32 | reference | 422,547 | 422,952 | +405 |
| entries-bounds | IndexView.entries, Iterator.next | hylix | 32 | reference | 602,738 | 605,165 | +2,427 |
| entries-bounds | IndexView.entries, Iterator.next | minima | 32 | reference | 425,943 | 426,965 | +1,022 |
| entries-bounds | IndexView.entries, Iterator.next | nyxus | 32 | reference | 425,864 | 426,965 | +1,101 |
| entries-country-after | IndexView.entries, Iterator.next | hylix | 32 | reference | 606,738 | 609,160 | +2,422 |
| entries-country-after | IndexView.entries, Iterator.next | minima | 32 | reference | 426,872 | 427,870 | +998 |
| entries-country-after | IndexView.entries, Iterator.next | nyxus | 32 | reference | 426,793 | 427,870 | +1,077 |
| entries-empty | IndexView.entries, Iterator.next | hylix | 32 | reference | 933,263 | 935,636 | +2,373 |
| entries-empty | IndexView.entries, Iterator.next | minima | 32 | reference | 422,704 | 423,966 | +1,262 |
| entries-empty | IndexView.entries, Iterator.next | nyxus | 32 | reference | 422,713 | 423,966 | +1,253 |
| entries-hint-exhausted | IndexView.entries, Iterator.size_hint | hylix | 32 | reference | 937,570 | 936,705 | -865 |
| entries-hint-exhausted | IndexView.entries, Iterator.size_hint | minima | 32 | reference | 504,629 | 505,136 | +507 |
| entries-hint-exhausted | IndexView.entries, Iterator.size_hint | nyxus | 32 | reference | 505,780 | 506,278 | +498 |
| entries-hint-filter | IndexView.entries, Iterator.size_hint | hylix | 32 | reference | 601,589 | 600,764 | -825 |
| entries-hint-filter | IndexView.entries, Iterator.size_hint | minima | 32 | reference | 506,084 | 506,623 | +539 |
| entries-hint-filter | IndexView.entries, Iterator.size_hint | nyxus | 32 | reference | 507,235 | 507,765 | +530 |
| entries-hint-initial | IndexView.entries, Iterator.size_hint | hylix | 32 | reference | 591,954 | 597,627 | +5,673 |
| entries-hint-initial | IndexView.entries, Iterator.size_hint | minima | 32 | reference | 504,302 | 505,257 | +955 |
| entries-hint-initial | IndexView.entries, Iterator.size_hint | nyxus | 32 | reference | 505,453 | 506,399 | +946 |
| entries-hint-partial | IndexView.entries, Iterator.size_hint | hylix | 32 | reference | 601,589 | 600,764 | -825 |
| entries-hint-partial | IndexView.entries, Iterator.size_hint | minima | 32 | reference | 506,084 | 506,623 | +539 |
| entries-hint-partial | IndexView.entries, Iterator.size_hint | nyxus | 32 | reference | 507,235 | 507,765 | +530 |
| entries-score | IndexView.entries, Iterator.next | hylix | 32 | reference | 625,128 | 629,143 | +4,015 |
| entries-score | IndexView.entries, Iterator.next | hylix | 1024 | reference | 1,017,190 | 1,024,306 | +7,116 |
| entries-score | IndexView.entries, Iterator.next | minima | 32 | reference | 430,355 | 431,178 | +823 |
| entries-score | IndexView.entries, Iterator.next | minima | 1024 | reference | 764,896 | 764,522 | -374 |
| entries-score | IndexView.entries, Iterator.next | nyxus | 32 | reference | 430,012 | 431,178 | +1,166 |
| entries-score | IndexView.entries, Iterator.next | nyxus | 1024 | reference | 843,805 | 844,522 | +717 |
| entries-text | IndexView.entries, Iterator.next | hylix | 32 | reference | 624,183 | 631,657 | +7,474 |
| entries-text | IndexView.entries, Iterator.next | minima | 32 | reference | 432,987 | 433,298 | +311 |
| entries-text | IndexView.entries, Iterator.next | nyxus | 32 | reference | 432,820 | 433,296 | +476 |
| entries-zero | IndexView.entries, Iterator.next | hylix | 32 | reference | 588,810 | 596,349 | +7,539 |
| entries-zero | IndexView.entries, Iterator.next | minima | 32 | reference | 422,526 | 423,877 | +1,351 |
| entries-zero | IndexView.entries, Iterator.next | nyxus | 32 | reference | 422,533 | 423,877 | +1,344 |
| frame-hit |  | hylix | 32 | reference | 342,479 | 342,616 | +137 |
| frame-hit |  | hylix | 1024 | reference | 342,479 | 342,616 | +137 |
| frame-hit |  | minima | 32 | reference | 261,780 | 261,905 | +125 |
| frame-hit |  | minima | 1024 | reference | 261,780 | 261,905 | +125 |
| frame-hit |  | nyxus | 32 | reference | 261,776 | 261,913 | +137 |
| frame-hit |  | nyxus | 1024 | reference | 261,776 | 261,913 | +137 |
| index-empty | IndexView.is_empty | hylix | 32 | reference | 588,839 | 588,949 | +110 |
| index-empty | IndexView.is_empty | hylix | 1024 | reference | 588,537 | 588,647 | +110 |
| index-empty | IndexView.is_empty | minima | 32 | reference | 422,555 | 422,670 | +115 |
| index-empty | IndexView.is_empty | minima | 1024 | reference | 422,555 | 422,670 | +115 |
| index-empty | IndexView.is_empty | nyxus | 32 | reference | 422,562 | 422,670 | +108 |
| index-empty | IndexView.is_empty | nyxus | 1024 | reference | 422,562 | 422,670 | +108 |
| index-empty-zero | IndexView.is_empty | hylix | 32 | reference | 932,972 | 933,082 | +110 |
| index-empty-zero | IndexView.is_empty | minima | 32 | reference | 422,555 | 422,670 | +115 |
| index-empty-zero | IndexView.is_empty | nyxus | 32 | reference | 422,562 | 422,670 | +108 |
| index-first-hit | IndexView.first | hylix | 32 | reference | 596,594 | 596,663 | +69 |
| index-first-hit | IndexView.first | minima | 32 | reference | 424,317 | 424,389 | +72 |
| index-first-hit | IndexView.first | nyxus | 32 | reference | 424,324 | 424,391 | +67 |
| index-first-miss | IndexView.first | hylix | 32 | reference | 596,245 | 596,320 | +75 |
| index-first-miss | IndexView.first | minima | 32 | reference | 423,489 | 423,567 | +78 |
| index-first-miss | IndexView.first | nyxus | 32 | reference | 423,496 | 423,569 | +73 |
| index-first-name | IndexView.first | hylix | 32 | reference | 606,789 | 606,875 | +86 |
| index-first-name | IndexView.first | minima | 32 | reference | 510,023 | 510,114 | +91 |
| index-first-name | IndexView.first | nyxus | 32 | reference | 510,263 | 510,345 | +82 |
| index-length | IndexView.len | hylix | 32 | reference | 588,837 | 588,947 | +110 |
| index-length | IndexView.len | hylix | 1024 | reference | 588,735 | 588,845 | +110 |
| index-length | IndexView.len | minima | 32 | reference | 422,553 | 422,666 | +113 |
| index-length | IndexView.len | minima | 1024 | reference | 422,753 | 422,866 | +113 |
| index-length | IndexView.len | nyxus | 32 | reference | 422,560 | 422,666 | +106 |
| index-length | IndexView.len | nyxus | 1024 | reference | 422,760 | 422,866 | +106 |
| index-length-zero | IndexView.len | hylix | 32 | reference | 932,970 | 933,080 | +110 |
| index-length-zero | IndexView.len | minima | 32 | reference | 422,553 | 422,666 | +113 |
| index-length-zero | IndexView.len | nyxus | 32 | reference | 422,560 | 422,666 | +106 |
| index-rows-bounds | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 625,220 | 628,154 | +2,934 |
| index-rows-bounds | TableRead.index_rows, Iterator.next | minima | 32 | reference | 599,668 | 601,737 | +2,069 |
| index-rows-bounds | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 428,589 | 430,086 | +1,497 |
| index-rows-country-after | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 629,617 | 632,546 | +2,929 |
| index-rows-country-after | TableRead.index_rows, Iterator.next | minima | 32 | reference | 599,857 | 601,902 | +2,045 |
| index-rows-country-after | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 428,778 | 430,251 | +1,473 |
| index-rows-empty | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 933,263 | 935,678 | +2,415 |
| index-rows-empty | TableRead.index_rows, Iterator.next | minima | 32 | reference | 422,704 | 424,061 | +1,357 |
| index-rows-empty | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 422,713 | 423,987 | +1,274 |
| index-rows-score | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 714,650 | 720,531 | +5,881 |
| index-rows-score | TableRead.index_rows, Iterator.next | hylix | 1024 | reference | 2,098,322 | 2,111,189 | +12,867 |
| index-rows-score | TableRead.index_rows, Iterator.next | minima | 32 | reference | 644,054 | 648,908 | +4,854 |
| index-rows-score | TableRead.index_rows, Iterator.next | minima | 1024 | reference | 1,199,547 | 1,211,536 | +11,989 |
| index-rows-score | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 439,711 | 442,370 | +2,659 |
| index-rows-score | TableRead.index_rows, Iterator.next | nyxus | 1024 | reference | 980,956 | 986,301 | +5,345 |
| index-rows-text | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 664,495 | 671,961 | +7,466 |
| index-rows-text | TableRead.index_rows, Iterator.next | minima | 32 | reference | 613,945 | 615,623 | +1,678 |
| index-rows-text | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 431,778 | 432,292 | +514 |
| index-rows-zero | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 588,810 | 596,358 | +7,548 |
| index-rows-zero | TableRead.index_rows, Iterator.next | minima | 32 | reference | 422,526 | 423,892 | +1,366 |
| index-rows-zero | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 422,533 | 423,890 | +1,357 |
| index-scan-bounds | IndexView.scan, Iterator.next | hylix | 32 | reference | 602,680 | 603,041 | +361 |
| index-scan-bounds | IndexView.scan, Iterator.next | minima | 32 | reference | 425,887 | 506,922 | +81,035 |
| index-scan-bounds | IndexView.scan, Iterator.next | nyxus | 32 | reference | 425,808 | 507,155 | +81,347 |
| index-scan-country-after | IndexView.scan, Iterator.next | hylix | 32 | reference | 606,680 | 607,035 | +355 |
| index-scan-country-after | IndexView.scan, Iterator.next | minima | 32 | reference | 426,816 | 507,829 | +81,013 |
| index-scan-country-after | IndexView.scan, Iterator.next | nyxus | 32 | reference | 426,737 | 508,062 | +81,325 |
| index-scan-empty | IndexView.scan, Iterator.next | hylix | 32 | reference | 933,263 | 936,774 | +3,511 |
| index-scan-empty | IndexView.scan, Iterator.next | minima | 32 | reference | 422,704 | 506,233 | +83,529 |
| index-scan-empty | IndexView.scan, Iterator.next | nyxus | 32 | reference | 422,713 | 506,233 | +83,520 |
| index-scan-score | IndexView.scan, Iterator.next | hylix | 32 | reference | 624,872 | 625,671 | +799 |
| index-scan-score | IndexView.scan, Iterator.next | hylix | 1024 | reference | 1,016,396 | 1,010,005 | -6,391 |
| index-scan-score | IndexView.scan, Iterator.next | minima | 32 | reference | 430,099 | 510,732 | +80,633 |
| index-scan-score | IndexView.scan, Iterator.next | minima | 1024 | reference | 764,104 | 838,555 | +74,451 |
| index-scan-score | IndexView.scan, Iterator.next | nyxus | 32 | reference | 429,756 | 510,732 | +80,976 |
| index-scan-score | IndexView.scan, Iterator.next | nyxus | 1024 | reference | 843,013 | 918,555 | +75,542 |
| index-scan-text | IndexView.scan, Iterator.next | hylix | 32 | reference | 624,061 | 624,544 | +483 |
| index-scan-text | IndexView.scan, Iterator.next | minima | 32 | reference | 432,873 | 513,689 | +80,816 |
| index-scan-text | IndexView.scan, Iterator.next | nyxus | 32 | reference | 432,706 | 513,687 | +80,981 |
| index-scan-zero | IndexView.scan, Iterator.next | hylix | 32 | reference | 588,810 | 589,096 | +286 |
| index-scan-zero | IndexView.scan, Iterator.next | minima | 32 | reference | 422,526 | 422,819 | +293 |
| index-scan-zero | IndexView.scan, Iterator.next | nyxus | 32 | reference | 422,533 | 422,819 | +286 |
| index-view | TableRead.index | hylix | 32 | reference | 588,776 | 588,906 | +130 |
| index-view | TableRead.index | minima | 32 | reference | 422,492 | 422,627 | +135 |
| index-view | TableRead.index | nyxus | 32 | reference | 422,499 | 422,627 | +128 |
| insert-bad-canonical-null | Database.insert | hylix | 32 | reference | 591,021 | 672,527 | +81,506 |
| insert-bad-canonical-null | Database.insert | minima | 32 | flat | 505,061 | 505,359 | +298 |
| insert-bad-canonical-null | Database.insert | nyxus | 32 | reference | 505,057 | 505,262 | +205 |
| insert-batch-0 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 342,695 | 422,827 | +80,132 |
| insert-batch-0 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 261,984 | 261,832 | -152 |
| insert-batch-0 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 261,992 | 261,840 | -152 |
| insert-batch-1 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 907,110 | 1,069,697 | +162,587 |
| insert-batch-1 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,004,355 | 1,004,191 | -164 |
| insert-batch-1 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 845,172 | 845,415 | +243 |
| insert-batch-100 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | flat | 9,172,060 | 9,588,447 | +416,387 |
| insert-batch-100 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 3,074,996 | 3,048,003 | -26,993 |
| insert-batch-100 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | flat | 2,823,137 | 3,226,142 | +403,005 |
| insert-batch-16 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | flat | 2,015,608 | 2,228,829 | +213,221 |
| insert-batch-16 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,279,217 | 1,274,988 | -4,229 |
| insert-batch-16 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 1,105,439 | 1,108,247 | +2,808 |
| insert-batch-failure-0 | Database.insert_many | hylix | 32 | reference | 910,466 | 749,202 | -161,264 |
| insert-batch-failure-0 | Database.insert_many | minima | 32 | reference | 580,034 | 580,201 | +167 |
| insert-batch-failure-0 | Database.insert_many | nyxus | 32 | reference | 579,772 | 579,860 | +88 |
| insert-batch-failure-15 | Database.insert_many | hylix | 32 | flat | 1,945,744 | 2,157,174 | +211,430 |
| insert-batch-failure-15 | Database.insert_many | minima | 32 | reference | 1,268,264 | 1,264,366 | -3,898 |
| insert-batch-failure-15 | Database.insert_many | nyxus | 32 | reference | 1,095,119 | 1,097,772 | +2,653 |
| insert-batch-failure-7 | Database.insert_many | hylix | 32 | flat | 1,384,991 | 1,565,869 | +180,878 |
| insert-batch-failure-7 | Database.insert_many | minima | 32 | reference | 1,148,736 | 1,147,006 | -1,730 |
| insert-batch-failure-7 | Database.insert_many | nyxus | 32 | reference | 982,291 | 983,576 | +1,285 |
| insert-batch-suffix | Database.insert_many | hylix | 32 | flat | 1,381,116 | 1,561,181 | +180,065 |
| insert-batch-suffix | Database.insert_many | minima | 32 | reference | 1,147,643 | 1,145,853 | -1,790 |
| insert-batch-suffix | Database.insert_many | nyxus | 32 | reference | 981,696 | 982,965 | +1,269 |
| insert-duplicate | Database.insert | hylix | 32 | reference | 835,312 | 674,318 | -160,994 |
| insert-duplicate | Database.insert | minima | 32 | reference | 504,843 | 505,050 | +207 |
| insert-duplicate | Database.insert | nyxus | 32 | reference | 504,621 | 504,751 | +130 |
| insert-four-minimum | Database.insert | hylix | 32 | reference | 904,981 | 1,068,024 | +163,043 |
| insert-four-minimum | Database.insert | minima | 32 | reference | 998,874 | 998,825 | -49 |
| insert-four-minimum | Database.insert | nyxus | 32 | reference | 839,755 | 839,982 | +227 |
| insert-invalid-age | Database.insert | hylix | 32 | reference | 834,834 | 674,079 | -160,755 |
| insert-invalid-age | Database.insert | minima | 32 | reference | 505,486 | 505,510 | +24 |
| insert-invalid-age | Database.insert | nyxus | 32 | reference | 505,622 | 505,650 | +28 |
| insert-long-name | Database.insert | hylix | 32 | reference | 343,520 | 423,891 | +80,371 |
| insert-long-name | Database.insert | minima | 32 | reference | 342,812 | 342,810 | -2 |
| insert-long-name | Database.insert | nyxus | 32 | reference | 343,957 | 343,963 | +6 |
| insert-missing-parent | Database.insert | hylix | 32 | reference | 684,310 | 765,811 | +81,501 |
| insert-missing-parent | Database.insert | minima | 32 | flat | 505,459 | 505,724 | +265 |
| insert-missing-parent | Database.insert | nyxus | 32 | reference | 505,430 | 505,574 | +144 |
| insert-self-reference | Database.insert | hylix | 32 | reference | 950,055 | 1,032,397 | +82,342 |
| insert-self-reference | Database.insert | minima | 32 | reference | 989,422 | 990,257 | +835 |
| insert-self-reference | Database.insert | nyxus | 32 | reference | 829,956 | 830,182 | +226 |
| insert-sparse-absent | Database.insert | hylix | 32 | reference | 848,730 | 1,011,290 | +162,560 |
| insert-sparse-absent | Database.insert | minima | 32 | reference | 987,805 | 987,513 | -292 |
| insert-sparse-absent | Database.insert | nyxus | 32 | flat | 828,662 | 828,740 | +78 |
| insert-table-0 | Database.insert | hylix | 32 | reference | 848,349 | 1,010,858 | +162,509 |
| insert-table-0 | Database.insert | hylix | 1024 | reference | 1,331,185 | 1,493,694 | +162,509 |
| insert-table-0 | Database.insert | minima | 32 | reference | 907,266 | 907,460 | +194 |
| insert-table-0 | Database.insert | minima | 1024 | reference | 826,575 | 826,769 | +194 |
| insert-table-0 | Database.insert | nyxus | 32 | reference | 828,557 | 828,639 | +82 |
| insert-table-0 | Database.insert | nyxus | 1024 | reference | 746,076 | 746,158 | +82 |
| insert-table-1 | Database.insert | hylix | 32 | reference | 859,152 | 1,021,722 | +162,570 |
| insert-table-1 | Database.insert | minima | 32 | reference | 988,399 | 988,107 | -292 |
| insert-table-1 | Database.insert | nyxus | 32 | flat | 829,298 | 829,332 | +34 |
| insert-table-10 | Database.insert | hylix | 32 | reference | 860,935 | 1,023,562 | +162,627 |
| insert-table-10 | Database.insert | minima | 32 | reference | 988,555 | 988,313 | -242 |
| insert-table-10 | Database.insert | nyxus | 32 | reference | 829,448 | 829,457 | +9 |
| insert-table-11 | Database.insert | hylix | 32 | reference | 848,406 | 1,010,969 | +162,563 |
| insert-table-11 | Database.insert | minima | 32 | reference | 907,717 | 907,477 | -240 |
| insert-table-11 | Database.insert | nyxus | 32 | reference | 828,643 | 828,656 | +13 |
| insert-table-2 | Database.insert | hylix | 32 | reference | 904,981 | 1,068,024 | +163,043 |
| insert-table-2 | Database.insert | hylix | 1024 | flat | 2,148,263 | 2,448,565 | +300,302 |
| insert-table-2 | Database.insert | minima | 32 | reference | 998,874 | 998,825 | -49 |
| insert-table-2 | Database.insert | minima | 1024 | reference | 1,163,039 | 1,162,990 | -49 |
| insert-table-2 | Database.insert | nyxus | 32 | reference | 839,755 | 839,982 | +227 |
| insert-table-2 | Database.insert | nyxus | 1024 | reference | 1,162,186 | 1,162,377 | +191 |
| insert-table-3 | Database.insert | hylix | 32 | reference | 884,511 | 1,052,843 | +168,332 |
| insert-table-3 | Database.insert | minima | 32 | reference | 1,005,819 | 1,006,654 | +835 |
| insert-table-3 | Database.insert | nyxus | 32 | flat | 838,790 | 847,733 | +8,943 |
| insert-table-4 | Database.insert | hylix | 32 | reference | 859,117 | 1,021,683 | +162,566 |
| insert-table-4 | Database.insert | minima | 32 | reference | 988,367 | 988,083 | -284 |
| insert-table-4 | Database.insert | nyxus | 32 | flat | 829,221 | 829,310 | +89 |
| insert-unique | Database.insert | hylix | 32 | reference | 840,948 | 688,037 | -152,911 |
| insert-unique | Database.insert | minima | 32 | reference | 506,696 | 510,233 | +3,537 |
| insert-unique | Database.insert | nyxus | 32 | reference | 506,784 | 510,024 | +3,240 |
| key-codec | Key.encode, Key.decode | hylix | 32 | reference | 343,597 | 343,544 | -53 |
| key-codec | Key.encode, Key.decode | minima | 32 | reference | 262,916 | 262,851 | -65 |
| key-codec | Key.encode, Key.decode | nyxus | 32 | reference | 262,912 | 262,859 | -53 |
| length-nonempty | TableRead.len | hylix | 32 | reference | 588,822 | 589,229 | +407 |
| length-nonempty | TableRead.len | hylix | 1024 | reference | 588,720 | 589,127 | +407 |
| length-nonempty | TableRead.len | minima | 32 | reference | 422,538 | 422,958 | +420 |
| length-nonempty | TableRead.len | minima | 1024 | reference | 422,738 | 423,158 | +420 |
| length-nonempty | TableRead.len | nyxus | 32 | reference | 422,545 | 422,950 | +405 |
| length-nonempty | TableRead.len | nyxus | 1024 | reference | 422,745 | 423,150 | +405 |
| length-zero | TableRead.len | hylix | 32 | reference | 932,955 | 933,362 | +407 |
| length-zero | TableRead.len | minima | 32 | reference | 422,538 | 422,958 | +420 |
| length-zero | TableRead.len | nyxus | 32 | reference | 422,545 | 422,950 | +405 |
| lookup-error | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 599,130 | 599,964 | +834 |
| lookup-error | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 588,834 | 589,812 | +978 |
| lookup-error | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 505,826 | 506,675 | +849 |
| lookup-filter | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 611,932 | 613,112 | +1,180 |
| lookup-filter | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 598,994 | 600,409 | +1,415 |
| lookup-filter | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 511,555 | 512,750 | +1,195 |
| lookup-hint-exhausted | TableRead.lookup, Iterator.size_hint | hylix | 32 | reference | 935,585 | 936,308 | +723 |
| lookup-hint-exhausted | TableRead.lookup, Iterator.size_hint | minima | 32 | reference | 505,011 | 505,694 | +683 |
| lookup-hint-exhausted | TableRead.lookup, Iterator.size_hint | nyxus | 32 | reference | 506,075 | 506,740 | +665 |
| lookup-hint-filter | TableRead.lookup, Iterator.size_hint | hylix | 32 | reference | 597,650 | 598,301 | +651 |
| lookup-hint-filter | TableRead.lookup, Iterator.size_hint | minima | 32 | reference | 588,821 | 589,519 | +698 |
| lookup-hint-filter | TableRead.lookup, Iterator.size_hint | nyxus | 32 | reference | 507,151 | 507,799 | +648 |
| lookup-hint-initial | TableRead.lookup, Iterator.size_hint | hylix | 32 | reference | 590,432 | 590,911 | +479 |
| lookup-hint-initial | TableRead.lookup, Iterator.size_hint | minima | 32 | reference | 504,146 | 504,638 | +492 |
| lookup-hint-initial | TableRead.lookup, Iterator.size_hint | nyxus | 32 | reference | 505,295 | 505,772 | +477 |
| lookup-hint-partial | TableRead.lookup, Iterator.size_hint | hylix | 32 | reference | 597,273 | 597,891 | +618 |
| lookup-hint-partial | TableRead.lookup, Iterator.size_hint | minima | 32 | reference | 588,407 | 589,101 | +694 |
| lookup-hint-partial | TableRead.lookup, Iterator.size_hint | nyxus | 32 | reference | 506,771 | 507,393 | +622 |
| lookup-ordered | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 606,487 | 607,491 | +1,004 |
| lookup-ordered | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 594,384 | 595,590 | +1,206 |
| lookup-ordered | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 509,770 | 510,775 | +1,005 |
| lookup-prefix | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 598,387 | 599,093 | +706 |
| lookup-prefix | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 590,340 | 591,120 | +780 |
| lookup-prefix | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 508,471 | 509,168 | +697 |
| lookup-take | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 598,378 | 599,035 | +657 |
| lookup-take | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 590,331 | 591,062 | +731 |
| lookup-take | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 508,462 | 509,123 | +661 |
| lookup-zero | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 590,030 | 590,506 | +476 |
| lookup-zero | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 503,744 | 504,231 | +487 |
| lookup-zero | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 504,893 | 505,367 | +474 |
| migration-12 | migration.migrate, migration.Owned, migration.New | hylix | 32 | flat | 19,776,398 | 43,457,324 | +23,680,926 |
| migration-12 | migration.migrate, migration.Owned, migration.New | nyxus | 32 | flat | 35,097,946 | 125,279,869 | +90,181,923 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | hylix | 32 | flat | 20,822,135 | 42,906,465 | +22,084,330 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | hylix | 1024 | flat | 91,428,302 | 114,566,503 | +23,138,201 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | minima | 32 | flat | 41,071,887 | 166,679,054 | +125,607,167 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | minima | 1024 | flat | 76,652,105 | 201,874,051 | +125,221,946 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | nyxus | 32 | flat | 35,495,972 | 125,404,231 | +89,908,259 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | nyxus | 1024 | flat | 69,356,241 | 159,555,287 | +90,199,046 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | hylix | 32 | flat | 19,553,146 | 44,057,008 | +24,503,862 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | hylix | 1024 | flat | 28,271,098 | 142,924,791 | +114,653,693 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | minima | 32 | flat | 40,848,542 | 166,738,222 | +125,889,680 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | minima | 1024 | flat | 45,886,151 | 192,403,666 | +146,517,515 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | nyxus | 32 | flat | 35,103,175 | 125,270,556 | +90,167,381 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | nyxus | 1024 | flat | 38,503,513 | 148,879,706 | +110,376,193 |
| migration-22 | migration.migrate, migration.Consume, migration.New | hylix | 32 | flat | 19,553,146 | 43,225,096 | +23,671,950 |
| migration-22 | migration.migrate, migration.Consume, migration.New | hylix | 1024 | flat | 28,271,098 | 121,396,666 | +93,125,568 |
| migration-22 | migration.migrate, migration.Consume, migration.New | minima | 32 | flat | 40,848,670 | 166,738,440 | +125,889,770 |
| migration-22 | migration.migrate, migration.Consume, migration.New | minima | 1024 | flat | 45,890,247 | 192,411,820 | +146,521,573 |
| migration-22 | migration.migrate, migration.Consume, migration.New | nyxus | 32 | flat | 35,103,303 | 125,284,249 | +90,180,946 |
| migration-22 | migration.migrate, migration.Consume, migration.New | nyxus | 1024 | flat | 38,507,609 | 147,904,088 | +109,396,479 |
| migration-23 | migration.migrate, migration.Drop, migration.New | hylix | 32 | flat | 19,398,677 | 41,539,269 | +22,140,592 |
| migration-23 | migration.migrate, migration.Drop, migration.New | minima | 32 | flat | 40,508,477 | 166,118,387 | +125,609,910 |
| migration-23 | migration.migrate, migration.Drop, migration.New | nyxus | 32 | flat | 35,060,499 | 124,965,995 | +89,905,496 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | hylix | 32 | flat | 21,052,568 | 44,365,271 | +23,312,703 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | hylix | 1024 | flat | 96,002,255 | 160,995,378 | +64,993,123 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | minima | 32 | flat | 41,100,030 | 167,132,703 | +126,032,673 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | minima | 1024 | flat | 77,837,052 | 212,166,422 | +134,329,370 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | nyxus | 32 | flat | 35,505,301 | 125,494,503 | +89,989,202 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | nyxus | 1024 | flat | 70,399,726 | 165,402,137 | +95,002,411 |
| migration-26 | migration.migrate, migration.Seed, migration.New, migration.TableSink.store | hylix | 32 | flat | 20,000,513 | 42,151,929 | +22,151,416 |
| migration-26 | migration.migrate, migration.Seed, migration.New, migration.TableSink.store | minima | 32 | flat | 40,941,912 | 166,576,783 | +125,634,871 |
| migration-26 | migration.migrate, migration.Seed, migration.New, migration.TableSink.store | nyxus | 32 | flat | 35,300,040 | 125,216,980 | +89,916,940 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | hylix | 32 | flat | 18,318,981 | 35,122,226 | +16,803,245 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | hylix | 1024 | flat | 106,775,445 | 143,345,487 | +36,570,042 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | minima | 32 | flat | 29,054,950 | 122,950,330 | +93,895,380 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | minima | 1024 | flat | 72,744,007 | 165,324,376 | +92,580,369 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | nyxus | 32 | flat | 25,221,727 | 93,127,745 | +67,906,018 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | nyxus | 1024 | flat | 63,515,578 | 132,210,194 | +68,694,616 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | hylix | 32 | flat | 17,541,240 | 38,266,992 | +20,725,752 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | hylix | 1024 | flat | 26,259,192 | 137,134,775 | +110,875,583 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | minima | 32 | flat | 34,621,764 | 144,368,066 | +109,746,302 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | minima | 1024 | flat | 39,659,373 | 170,033,510 | +130,374,137 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | nyxus | 32 | flat | 29,763,042 | 108,511,205 | +78,748,163 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | nyxus | 1024 | flat | 33,163,380 | 132,120,355 | +98,956,975 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | hylix | 32 | flat | 16,296,519 | 30,222,935 | +13,926,416 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | hylix | 1024 | flat | 16,443,563 | 30,361,404 | +13,917,841 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | minima | 32 | flat | 28,074,475 | 99,735,170 | +71,660,695 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | minima | 1024 | flat | 29,209,001 | 100,870,418 | +71,661,417 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | nyxus | 32 | flat | 24,711,120 | 74,972,196 | +50,261,076 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | nyxus | 1024 | flat | 26,306,924 | 76,452,278 | +50,145,354 |
| minima-resource-construction | Resources.minima | minima | 32 | reference | 507,497 | 507,497 | +0 |
| minima-root | Database.minima_root | minima | 32 | reference | 582,606 | 1,545,182 | +962,576 |
| owning-body | Database.with_row, Ownership.payload | hylix | 32 | reference | 593,969 | 594,089 | +120 |
| owning-body | Database.with_row, Ownership.payload | nyxus | 32 | reference | 424,044 | 424,195 | +151 |
| owning-contains | Database.contains_key, Ownership.payload | hylix | 32 | reference | 588,941 | 589,102 | +161 |
| owning-contains | Database.contains_key, Ownership.payload | nyxus | 32 | reference | 422,599 | 422,745 | +146 |
| owning-projected | Database.with_row, Ownership.payload | hylix | 32 | reference | 591,113 | 591,238 | +125 |
| owning-projected | Database.with_row, Ownership.payload | nyxus | 32 | reference | 423,377 | 423,527 | +150 |
| owning-replace | Database.replace, Ownership.retire | hylix | 32 | reference | 864,527 | 1,029,535 | +165,008 |
| owning-replace | Database.replace, Ownership.retire | nyxus | 32 | flat | 833,692 | 834,017 | +325 |
| plan-accessors-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 364,867 | 364,619 | -248 |
| plan-accessors-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 363,229 | 362,975 | -254 |
| plan-accessors-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 364,182 | 363,934 | -248 |
| plan-accessors-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 343,259 | 343,102 | -157 |
| plan-accessors-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 262,574 | 262,411 | -163 |
| plan-accessors-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 262,574 | 262,417 | -157 |
| plan-accessors-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 369,076 | 368,759 | -317 |
| plan-accessors-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 367,205 | 366,882 | -323 |
| plan-accessors-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 368,391 | 368,074 | -317 |
| plan-accessors-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 363,341 | 363,208 | -133 |
| plan-accessors-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 361,703 | 361,564 | -139 |
| plan-accessors-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 362,656 | 362,523 | -133 |
| planner-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 364,867 | 364,619 | -248 |
| planner-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 363,229 | 362,975 | -254 |
| planner-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 364,182 | 363,934 | -248 |
| planner-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 343,259 | 343,102 | -157 |
| planner-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 262,574 | 262,411 | -163 |
| planner-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 262,574 | 262,417 | -157 |
| planner-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 369,076 | 368,759 | -317 |
| planner-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 367,205 | 366,882 | -323 |
| planner-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 368,391 | 368,074 | -317 |
| planner-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 363,341 | 363,208 | -133 |
| planner-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 361,703 | 361,564 | -139 |
| planner-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 362,656 | 362,523 | -133 |
| query-view | TableRead.query | hylix | 32 | reference | 588,776 | 588,636 | -140 |
| query-view | TableRead.query | minima | 32 | reference | 422,492 | 422,328 | -164 |
| query-view | TableRead.query | nyxus | 32 | reference | 422,499 | 422,336 | -163 |
| read-empty-hit | Database.read | hylix | 32 | reference | 588,769 | 589,176 | +407 |
| read-empty-hit | Database.read | hylix | 1024 | reference | 588,467 | 588,874 | +407 |
| read-empty-hit | Database.read | minima | 32 | reference | 422,485 | 422,905 | +420 |
| read-empty-hit | Database.read | minima | 1024 | reference | 422,485 | 422,905 | +420 |
| read-empty-hit | Database.read | nyxus | 32 | reference | 422,492 | 422,897 | +405 |
| read-empty-hit | Database.read | nyxus | 1024 | reference | 422,492 | 422,897 | +405 |
| relationship-cascade | Database.remove_with_effects, Foreign.cascade | hylix | 32 | reference | 981,050 | 988,608 | +7,558 |
| relationship-cascade | Database.remove_with_effects, Foreign.cascade | minima | 32 | reference | 839,280 | 845,348 | +6,068 |
| relationship-cascade | Database.remove_with_effects, Foreign.cascade | nyxus | 32 | reference | 512,397 | 520,169 | +7,772 |
| relationship-cascade-bound-bytes | Database.remove_with_effects | hylix | 32 | reference | 587,731 | 587,964 | +233 |
| relationship-cascade-bound-bytes | Database.remove_with_effects | minima | 32 | reference | 502,789 | 503,064 | +275 |
| relationship-cascade-bound-bytes | Database.remove_with_effects | nyxus | 32 | reference | 422,271 | 422,519 | +248 |
| relationship-cascade-bound-edges | Database.remove_with_effects | hylix | 32 | reference | 679,300 | 679,771 | +471 |
| relationship-cascade-bound-edges | Database.remove_with_effects | minima | 32 | reference | 508,645 | 509,238 | +593 |
| relationship-cascade-bound-edges | Database.remove_with_effects | nyxus | 32 | reference | 507,388 | 507,926 | +538 |
| relationship-cascade-bound-rows | Database.remove_with_effects | hylix | 32 | reference | 679,385 | 679,808 | +423 |
| relationship-cascade-bound-rows | Database.remove_with_effects | minima | 32 | reference | 508,299 | 508,844 | +545 |
| relationship-cascade-bound-rows | Database.remove_with_effects | nyxus | 32 | reference | 507,042 | 507,532 | +490 |
| relationship-cycle-diamond | Database.remove_with_effects, Cascade.dedup | hylix | 32 | reference | 994,542 | 1,003,070 | +8,528 |
| relationship-cycle-diamond | Database.remove_with_effects, Cascade.dedup | minima | 32 | reference | 687,349 | 694,507 | +7,158 |
| relationship-cycle-diamond | Database.remove_with_effects, Cascade.dedup | nyxus | 32 | reference | 516,999 | 525,980 | +8,981 |
| relationship-null | Database.remove_with_effects, Foreign.null | hylix | 32 | reference | 996,242 | 1,008,963 | +12,721 |
| relationship-null | Database.remove_with_effects, Foreign.null | minima | 32 | reference | 851,669 | 864,639 | +12,970 |
| relationship-null | Database.remove_with_effects, Foreign.null | nyxus | 32 | reference | 526,816 | 538,295 | +11,479 |
| relationship-null-alias | Database.remove | hylix | 32 | reference | 996,242 | 1,009,103 | +12,861 |
| relationship-null-alias | Database.remove | minima | 32 | reference | 851,669 | 864,779 | +13,110 |
| relationship-null-alias | Database.remove | nyxus | 32 | reference | 526,816 | 538,435 | +11,619 |
| relationship-null-conflict | Database.remove_with_effects, Foreign.null-conflict | hylix | 32 | reference | 709,088 | 712,286 | +3,198 |
| relationship-null-conflict | Database.remove_with_effects, Foreign.null-conflict | minima | 32 | reference | 600,785 | 605,380 | +4,595 |
| relationship-null-conflict | Database.remove_with_effects, Foreign.null-conflict | nyxus | 32 | reference | 519,679 | 522,798 | +3,119 |
| relationship-null-grouped | Database.remove_many, SetNull.grouped | hylix | 32 | reference | 1,033,942 | 1,049,306 | +15,364 |
| relationship-null-grouped | Database.remove_many, SetNull.grouped | minima | 32 | reference | 862,045 | 876,750 | +14,705 |
| relationship-null-grouped | Database.remove_many, SetNull.grouped | nyxus | 32 | reference | 533,589 | 547,970 | +14,381 |
| relationship-restrict | Database.remove_with_effects, Foreign.restrict | hylix | 32 | flat | 695,173 | 774,999 | +79,826 |
| relationship-restrict | Database.remove_with_effects, Foreign.restrict | minima | 32 | reference | 508,720 | 509,436 | +716 |
| relationship-restrict | Database.remove_with_effects, Foreign.restrict | nyxus | 32 | reference | 507,463 | 508,124 | +661 |
| remove-effects-existing | Database.remove_with_effects | hylix | 32 | reference | 983,351 | 983,627 | +276 |
| remove-effects-existing | Database.remove_with_effects | hylix | 1024 | flat | 2,003,836 | 2,065,101 | +61,265 |
| remove-effects-existing | Database.remove_with_effects | minima | 32 | flat | 670,454 | 671,051 | +597 |
| remove-effects-existing | Database.remove_with_effects | minima | 1024 | flat | 1,233,749 | 1,234,354 | +605 |
| remove-effects-existing | Database.remove_with_effects | nyxus | 32 | reference | 428,266 | 428,536 | +270 |
| remove-effects-existing | Database.remove_with_effects | nyxus | 1024 | reference | 1,071,561 | 1,071,831 | +270 |
| remove-effects-missing | Database.remove_with_effects | hylix | 32 | reference | 590,299 | 590,520 | +221 |
| remove-effects-missing | Database.remove_with_effects | minima | 32 | reference | 422,735 | 422,985 | +250 |
| remove-effects-missing | Database.remove_with_effects | nyxus | 32 | reference | 422,711 | 422,944 | +233 |
| remove-effects-missing-tiny-byte-budget | Database.remove_with_effects | hylix | 32 | reference | 590,125 | 590,316 | +191 |
| remove-effects-missing-tiny-byte-budget | Database.remove_with_effects | minima | 32 | reference | 422,659 | 422,867 | +208 |
| remove-effects-missing-tiny-byte-budget | Database.remove_with_effects | nyxus | 32 | reference | 422,570 | 422,757 | +187 |
| remove-effects-present-tiny-byte-budget | Database.remove_with_effects | hylix | 32 | reference | 590,039 | 590,230 | +191 |
| remove-effects-present-tiny-byte-budget | Database.remove_with_effects | minima | 32 | reference | 502,591 | 502,823 | +232 |
| remove-effects-present-tiny-byte-budget | Database.remove_with_effects | nyxus | 32 | reference | 422,030 | 422,254 | +224 |
| remove-existing | Database.remove | hylix | 32 | reference | 983,351 | 983,767 | +416 |
| remove-existing | Database.remove | hylix | 1024 | flat | 2,003,836 | 2,065,241 | +61,405 |
| remove-existing | Database.remove | minima | 32 | flat | 670,454 | 671,191 | +737 |
| remove-existing | Database.remove | minima | 1024 | flat | 1,233,749 | 1,234,494 | +745 |
| remove-existing | Database.remove | nyxus | 32 | reference | 428,266 | 428,676 | +410 |
| remove-existing | Database.remove | nyxus | 1024 | reference | 1,071,561 | 1,071,971 | +410 |
| remove-many-duplicates | Database.remove_many | hylix | 32 | reference | 1,149,142 | 1,156,041 | +6,899 |
| remove-many-duplicates | Database.remove_many | minima | 32 | flat | 1,011,847 | 1,017,969 | +6,122 |
| remove-many-duplicates | Database.remove_many | nyxus | 32 | flat | 846,984 | 855,008 | +8,024 |
| remove-many-missing | Database.remove_many | hylix | 32 | reference | 676,030 | 676,286 | +256 |
| remove-many-missing | Database.remove_many | minima | 32 | reference | 508,984 | 509,195 | +211 |
| remove-many-missing | Database.remove_many | nyxus | 32 | reference | 508,836 | 509,064 | +228 |
| remove-many-two | Database.remove_many | hylix | 32 | reference | 1,148,846 | 1,155,739 | +6,893 |
| remove-many-two | Database.remove_many | minima | 32 | flat | 1,011,551 | 1,017,671 | +6,120 |
| remove-many-two | Database.remove_many | nyxus | 32 | flat | 846,688 | 854,706 | +8,018 |
| remove-missing | Database.remove | hylix | 32 | reference | 590,299 | 590,538 | +239 |
| remove-missing | Database.remove | minima | 32 | reference | 422,735 | 423,003 | +268 |
| remove-missing | Database.remove | nyxus | 32 | reference | 422,711 | 422,962 | +251 |
| remove-missing-tiny-byte-budget | Database.remove | hylix | 32 | reference | 590,125 | 590,334 | +209 |
| remove-missing-tiny-byte-budget | Database.remove | minima | 32 | reference | 422,659 | 422,885 | +226 |
| remove-missing-tiny-byte-budget | Database.remove | nyxus | 32 | reference | 422,570 | 422,775 | +205 |
| remove-present-tiny-byte-budget | Database.remove | hylix | 32 | reference | 590,039 | 590,248 | +209 |
| remove-present-tiny-byte-budget | Database.remove | minima | 32 | reference | 502,591 | 502,841 | +250 |
| remove-present-tiny-byte-budget | Database.remove | nyxus | 32 | reference | 422,030 | 422,272 | +242 |
| replace-all-indexes | Database.replace | hylix | 32 | reference | 940,381 | 1,102,988 | +162,607 |
| replace-all-indexes | Database.replace | minima | 32 | reference | 674,647 | 674,678 | +31 |
| replace-all-indexes | Database.replace | nyxus | 32 | reference | 512,108 | 512,371 | +263 |
| replace-batch-0 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 342,695 | 422,827 | +80,132 |
| replace-batch-0 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 261,984 | 261,832 | -152 |
| replace-batch-0 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 261,992 | 261,840 | -152 |
| replace-batch-1 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 947,875 | 1,110,502 | +162,627 |
| replace-batch-1 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,008,529 | 1,008,560 | +31 |
| replace-batch-1 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 845,926 | 846,421 | +495 |
| replace-batch-100 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | flat | 13,527,134 | 14,381,354 | +854,220 |
| replace-batch-100 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 3,234,147 | 3,226,654 | -7,493 |
| replace-batch-100 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | flat | 2,791,992 | 2,834,838 | +42,846 |
| replace-batch-16 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 2,767,154 | 2,968,331 | +201,177 |
| replace-batch-16 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,344,800 | 1,343,691 | -1,109 |
| replace-batch-16 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | flat | 1,139,990 | 1,147,064 | +7,074 |
| replace-batch-failure-0 | Database.replace_many | hylix | 32 | reference | 909,057 | 747,795 | -161,262 |
| replace-batch-failure-0 | Database.replace_many | minima | 32 | reference | 579,594 | 579,726 | +132 |
| replace-batch-failure-0 | Database.replace_many | nyxus | 32 | reference | 579,795 | 579,894 | +99 |
| replace-batch-failure-15 | Database.replace_many | hylix | 32 | reference | 2,641,857 | 2,841,354 | +199,497 |
| replace-batch-failure-15 | Database.replace_many | minima | 32 | reference | 1,328,293 | 1,327,285 | -1,008 |
| replace-batch-failure-15 | Database.replace_many | nyxus | 32 | flat | 1,126,265 | 1,132,943 | +6,678 |
| replace-batch-failure-7 | Database.replace_many | hylix | 32 | reference | 1,747,458 | 1,926,320 | +178,862 |
| replace-batch-failure-7 | Database.replace_many | minima | 32 | reference | 1,182,418 | 1,182,018 | -400 |
| replace-batch-failure-7 | Database.replace_many | nyxus | 32 | flat | 1,002,926 | 1,006,220 | +3,294 |
| replace-batch-suffix | Database.replace_many | hylix | 32 | reference | 1,744,314 | 1,922,361 | +178,047 |
| replace-batch-suffix | Database.replace_many | minima | 32 | reference | 1,181,087 | 1,180,662 | -425 |
| replace-batch-suffix | Database.replace_many | nyxus | 32 | flat | 1,001,630 | 1,004,897 | +3,267 |
| replace-invalid | Database.replace | hylix | 32 | reference | 835,355 | 674,141 | -161,214 |
| replace-invalid | Database.replace | minima | 32 | reference | 505,912 | 505,919 | +7 |
| replace-invalid | Database.replace | nyxus | 32 | reference | 504,712 | 504,649 | -63 |
| replace-missing | Database.replace | hylix | 32 | reference | 834,401 | 673,105 | -161,296 |
| replace-missing | Database.replace | minima | 32 | reference | 504,901 | 504,977 | +76 |
| replace-missing | Database.replace | nyxus | 32 | reference | 505,142 | 505,134 | -8 |
| replace-same | Database.replace | hylix | 32 | reference | 840,685 | 1,003,153 | +162,468 |
| replace-same | Database.replace | minima | 32 | reference | 667,790 | 667,671 | -119 |
| replace-same | Database.replace | nyxus | 32 | reference | 505,225 | 505,364 | +139 |
| replace-score-only | Database.replace | hylix | 32 | reference | 869,980 | 1,032,487 | +162,507 |
| replace-score-only | Database.replace | hylix | 1024 | reference | 1,838,465 | 2,000,972 | +162,507 |
| replace-score-only | Database.replace | minima | 32 | reference | 669,260 | 669,176 | -84 |
| replace-score-only | Database.replace | minima | 1024 | reference | 1,149,812 | 1,149,736 | -76 |
| replace-score-only | Database.replace | nyxus | 32 | reference | 506,695 | 506,869 | +174 |
| replace-score-only | Database.replace | nyxus | 1024 | reference | 987,247 | 987,427 | +180 |
| replace-sparse-absence | Database.replace | hylix | 32 | reference | 843,744 | 1,005,786 | +162,042 |
| replace-sparse-absence | Database.replace | minima | 32 | reference | 667,992 | 667,673 | -319 |
| replace-sparse-absence | Database.replace | nyxus | 32 | reference | 505,418 | 505,390 | -28 |
| replace-sparse-presence | Database.replace | hylix | 32 | reference | 848,569 | 1,010,586 | +162,017 |
| replace-sparse-presence | Database.replace | minima | 32 | reference | 668,190 | 667,848 | -342 |
| replace-sparse-presence | Database.replace | nyxus | 32 | reference | 505,603 | 505,559 | -44 |
| replace-unique-refusal | Database.replace | hylix | 32 | reference | 840,839 | 688,281 | -152,558 |
| replace-unique-refusal | Database.replace | minima | 32 | reference | 508,175 | 511,656 | +3,481 |
| replace-unique-refusal | Database.replace | nyxus | 32 | reference | 506,971 | 510,195 | +3,224 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 685,418 | 673,742 | -11,676 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | hylix | 1024 | flat | 4,402,289 | 4,095,585 | -306,704 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 650,892 | 639,998 | -10,894 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | minima | 1024 | reference | 3,123,725 | 2,772,575 | -351,150 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 430,920 | 433,406 | +2,486 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 1024 | reference | 1,129,555 | 1,203,465 | +73,910 |
| rows-bounded | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 623,763 | 620,489 | -3,274 |
| rows-bounded | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 600,556 | 598,233 | -2,323 |
| rows-bounded | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 427,309 | 427,991 | +682 |
| rows-empty | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 935,013 | 934,029 | -984 |
| rows-empty | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 423,183 | 423,278 | +95 |
| rows-empty | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 423,031 | 423,214 | +183 |
| rows-filter | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 626,062 | 621,919 | -4,143 |
| rows-filter | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 606,352 | 603,261 | -3,091 |
| rows-filter | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 427,588 | 428,680 | +1,092 |
| rows-hint-exhausted | TableRead.rows, Iterator.size_hint | hylix | 32 | reference | 936,454 | 935,494 | -960 |
| rows-hint-exhausted | TableRead.rows, Iterator.size_hint | minima | 32 | reference | 504,632 | 504,741 | +109 |
| rows-hint-exhausted | TableRead.rows, Iterator.size_hint | nyxus | 32 | reference | 505,622 | 505,819 | +197 |
| rows-hint-filter | TableRead.rows, Iterator.size_hint | hylix | 32 | reference | 606,164 | 604,514 | -1,650 |
| rows-hint-filter | TableRead.rows, Iterator.size_hint | minima | 32 | reference | 590,187 | 589,667 | -520 |
| rows-hint-filter | TableRead.rows, Iterator.size_hint | nyxus | 32 | reference | 507,517 | 507,876 | +359 |
| rows-hint-initial | TableRead.rows, Iterator.size_hint | hylix | 32 | reference | 591,741 | 598,771 | +7,030 |
| rows-hint-initial | TableRead.rows, Iterator.size_hint | minima | 32 | reference | 504,266 | 504,907 | +641 |
| rows-hint-initial | TableRead.rows, Iterator.size_hint | nyxus | 32 | reference | 505,415 | 506,028 | +613 |
| rows-hint-partial | TableRead.rows, Iterator.size_hint | hylix | 32 | reference | 605,786 | 604,098 | -1,688 |
| rows-hint-partial | TableRead.rows, Iterator.size_hint | minima | 32 | reference | 589,803 | 589,249 | -554 |
| rows-hint-partial | TableRead.rows, Iterator.size_hint | nyxus | 32 | reference | 507,135 | 507,462 | +327 |
| rows-mapper-first | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 600,367 | 599,139 | -1,228 |
| rows-mapper-first | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 504,840 | 504,733 | -107 |
| rows-mapper-first | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 422,904 | 423,266 | +362 |
| rows-mapper-third | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 605,671 | 603,765 | -1,906 |
| rows-mapper-third | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 588,996 | 588,203 | -793 |
| rows-mapper-third | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 423,322 | 423,828 | +506 |
| rows-prefix | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 606,720 | 604,725 | -1,995 |
| rows-prefix | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 590,029 | 589,169 | -860 |
| rows-prefix | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 424,358 | 424,786 | +428 |
| rows-zero | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 589,526 | 589,325 | -201 |
| rows-zero | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 422,614 | 423,023 | +409 |
| rows-zero | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 422,621 | 423,007 | +386 |
| scan-keys-after | TableRead.scan_keys | hylix | 32 | reference | 614,722 | 616,871 | +2,149 |
| scan-keys-after | TableRead.scan_keys | minima | 32 | reference | 425,463 | 507,887 | +82,424 |
| scan-keys-after | TableRead.scan_keys | nyxus | 32 | reference | 425,470 | 508,029 | +82,559 |
| scan-keys-all | TableRead.scan_keys | hylix | 32 | reference | 620,573 | 623,509 | +2,936 |
| scan-keys-all | TableRead.scan_keys | hylix | 1024 | reference | 707,267 | 710,123 | +2,856 |
| scan-keys-all | TableRead.scan_keys | minima | 32 | reference | 424,590 | 507,052 | +82,462 |
| scan-keys-all | TableRead.scan_keys | minima | 1024 | reference | 584,660 | 667,122 | +82,462 |
| scan-keys-all | TableRead.scan_keys | nyxus | 32 | reference | 424,597 | 507,078 | +82,481 |
| scan-keys-all | TableRead.scan_keys | nyxus | 1024 | reference | 664,667 | 747,148 | +82,481 |
| scan-keys-bad-kind | TableRead.scan_keys | hylix | 32 | reference | 588,525 | 591,528 | +3,003 |
| scan-keys-bad-kind | TableRead.scan_keys | minima | 32 | reference | 422,243 | 505,252 | +83,009 |
| scan-keys-bad-kind | TableRead.scan_keys | nyxus | 32 | reference | 422,248 | 505,249 | +83,001 |
| scan-keys-bounded | TableRead.scan_keys | hylix | 32 | reference | 617,755 | 621,857 | +4,102 |
| scan-keys-bounded | TableRead.scan_keys | minima | 32 | reference | 424,709 | 508,030 | +83,321 |
| scan-keys-bounded | TableRead.scan_keys | nyxus | 32 | reference | 424,716 | 507,934 | +83,218 |
| scan-keys-empty | TableRead.scan_keys | hylix | 32 | reference | 933,166 | 936,451 | +3,285 |
| scan-keys-empty | TableRead.scan_keys | minima | 32 | reference | 422,671 | 505,682 | +83,011 |
| scan-keys-empty | TableRead.scan_keys | nyxus | 32 | reference | 422,678 | 505,674 | +82,996 |
| scan-keys-reversed | TableRead.scan_keys | hylix | 32 | reference | 588,847 | 591,888 | +3,041 |
| scan-keys-reversed | TableRead.scan_keys | minima | 32 | reference | 422,571 | 505,620 | +83,049 |
| scan-keys-reversed | TableRead.scan_keys | nyxus | 32 | reference | 422,578 | 505,612 | +83,034 |
| scan-keys-zero | TableRead.scan_keys | hylix | 32 | reference | 588,826 | 589,319 | +493 |
| scan-keys-zero | TableRead.scan_keys | minima | 32 | reference | 422,542 | 423,049 | +507 |
| scan-keys-zero | TableRead.scan_keys | nyxus | 32 | reference | 422,549 | 423,041 | +492 |
| table-contains-hit | TableRead.contains_key | hylix | 32 | reference | 590,601 | 591,037 | +436 |
| table-contains-hit | TableRead.contains_key | hylix | 1024 | reference | 674,024 | 674,462 | +438 |
| table-contains-hit | TableRead.contains_key | minima | 32 | reference | 503,187 | 503,633 | +446 |
| table-contains-hit | TableRead.contains_key | minima | 1024 | reference | 583,303 | 583,749 | +446 |
| table-contains-hit | TableRead.contains_key | nyxus | 32 | reference | 422,658 | 423,069 | +411 |
| table-contains-hit | TableRead.contains_key | nyxus | 1024 | reference | 502,776 | 503,187 | +411 |
| table-contains-miss | TableRead.contains_key | hylix | 32 | reference | 590,687 | 591,123 | +436 |
| table-contains-miss | TableRead.contains_key | minima | 32 | reference | 423,255 | 423,677 | +422 |
| table-contains-miss | TableRead.contains_key | nyxus | 32 | reference | 423,161 | 423,572 | +411 |
| table-with-row-hit | TableRead.with_row | hylix | 32 | reference | 592,401 | 592,814 | +413 |
| table-with-row-hit | TableRead.with_row | hylix | 1024 | reference | 675,840 | 676,253 | +413 |
| table-with-row-hit | TableRead.with_row | minima | 32 | reference | 504,762 | 505,219 | +457 |
| table-with-row-hit | TableRead.with_row | minima | 1024 | reference | 584,878 | 585,335 | +457 |
| table-with-row-hit | TableRead.with_row | nyxus | 32 | reference | 423,404 | 423,828 | +424 |
| table-with-row-hit | TableRead.with_row | nyxus | 1024 | reference | 503,526 | 503,950 | +424 |
| table-with-row-miss | TableRead.with_row | hylix | 32 | reference | 591,537 | 591,962 | +425 |
| table-with-row-miss | TableRead.with_row | minima | 32 | reference | 423,967 | 424,406 | +439 |
| table-with-row-miss | TableRead.with_row | nyxus | 32 | reference | 423,990 | 424,414 | +424 |
| text-empty | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | hylix | 32 | reference | 342,545 | 342,494 | -51 |
| text-empty | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | minima | 32 | reference | 261,864 | 261,801 | -63 |
| text-empty | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | nyxus | 32 | reference | 261,860 | 261,809 | -51 |
| text-overlength | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | hylix | 32 | reference | 344,487 | 344,525 | +38 |
| text-overlength | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | minima | 32 | reference | 342,666 | 342,687 | +21 |
| text-overlength | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | nyxus | 32 | reference | 343,802 | 343,840 | +38 |
| text-utf8-full | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | hylix | 32 | reference | 426,302 | 426,251 | -51 |
| text-utf8-full | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | minima | 32 | reference | 425,388 | 425,325 | -63 |
| text-utf8-full | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | nyxus | 32 | reference | 425,617 | 425,566 | -51 |
| text-valid | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | hylix | 32 | reference | 345,596 | 345,545 | -51 |
| text-valid | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | minima | 32 | reference | 344,682 | 344,619 | -63 |
| text-valid | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | nyxus | 32 | reference | 344,911 | 344,860 | -51 |
| update-all-indexes | Database.update_with | hylix | 32 | reference | 940,359 | 1,102,673 | +162,314 |
| update-all-indexes | Database.update_with | minima | 32 | reference | 674,625 | 674,728 | +103 |
| update-all-indexes | Database.update_with | nyxus | 32 | reference | 512,054 | 512,368 | +314 |
| update-factory-refusal | Database.update_with | hylix | 32 | reference | 835,057 | 673,173 | -161,884 |
| update-factory-refusal | Database.update_with | minima | 32 | reference | 505,636 | 505,689 | +53 |
| update-factory-refusal | Database.update_with | nyxus | 32 | reference | 504,404 | 504,410 | +6 |
| update-invalid | Database.update_with | hylix | 32 | reference | 835,333 | 673,842 | -161,491 |
| update-invalid | Database.update_with | minima | 32 | reference | 505,890 | 505,899 | +9 |
| update-invalid | Database.update_with | nyxus | 32 | reference | 504,658 | 504,618 | -40 |
| update-missing | Database.update_with | hylix | 32 | reference | 834,180 | 672,300 | -161,880 |
| update-missing | Database.update_with | minima | 32 | reference | 504,722 | 504,764 | +42 |
| update-missing | Database.update_with | nyxus | 32 | reference | 504,963 | 504,944 | -19 |
| update-same | Database.update_with | hylix | 32 | reference | 840,663 | 1,002,838 | +162,175 |
| update-same | Database.update_with | minima | 32 | reference | 667,768 | 667,721 | -47 |
| update-same | Database.update_with | nyxus | 32 | reference | 505,171 | 505,361 | +190 |
| update-score-only | Database.update_with | hylix | 32 | reference | 869,958 | 1,032,172 | +162,214 |
| update-score-only | Database.update_with | hylix | 1024 | reference | 1,838,443 | 2,000,657 | +162,214 |
| update-score-only | Database.update_with | minima | 32 | reference | 669,238 | 669,226 | -12 |
| update-score-only | Database.update_with | minima | 1024 | reference | 1,149,790 | 1,149,778 | -12 |
| update-score-only | Database.update_with | nyxus | 32 | reference | 506,641 | 506,866 | +225 |
| update-score-only | Database.update_with | nyxus | 1024 | reference | 987,193 | 987,420 | +227 |
| upsert-all-indexes | Database.upsert | hylix | 32 | reference | 940,372 | 1,102,994 | +162,622 |
| upsert-all-indexes | Database.upsert | minima | 32 | reference | 674,642 | 674,681 | +39 |
| upsert-all-indexes | Database.upsert | nyxus | 32 | reference | 512,103 | 512,599 | +496 |
| upsert-batch-0 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 342,695 | 422,827 | +80,132 |
| upsert-batch-0 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 261,984 | 261,832 | -152 |
| upsert-batch-0 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 261,992 | 261,840 | -152 |
| upsert-batch-1 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 907,103 | 1,069,695 | +162,592 |
| upsert-batch-1 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,004,350 | 1,004,191 | -159 |
| upsert-batch-1 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 845,167 | 845,415 | +248 |
| upsert-batch-100 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | flat | 9,171,360 | 9,588,247 | +416,887 |
| upsert-batch-100 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 3,074,496 | 3,048,003 | -26,493 |
| upsert-batch-100 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | flat | 2,822,637 | 3,226,142 | +403,505 |
| upsert-batch-16 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | flat | 2,015,496 | 2,228,797 | +213,301 |
| upsert-batch-16 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,279,137 | 1,274,988 | -4,149 |
| upsert-batch-16 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 1,105,359 | 1,108,247 | +2,888 |
| upsert-batch-failure-0 | Database.upsert_many | hylix | 32 | reference | 909,494 | 748,328 | -161,166 |
| upsert-batch-failure-0 | Database.upsert_many | minima | 32 | reference | 580,091 | 580,146 | +55 |
| upsert-batch-failure-0 | Database.upsert_many | nyxus | 32 | reference | 578,851 | 578,875 | +24 |
| upsert-batch-failure-15 | Database.upsert_many | hylix | 32 | reference | 2,641,514 | 2,841,212 | +199,698 |
| upsert-batch-failure-15 | Database.upsert_many | minima | 32 | reference | 1,328,721 | 1,327,711 | -1,010 |
| upsert-batch-failure-15 | Database.upsert_many | nyxus | 32 | flat | 1,125,252 | 1,131,930 | +6,678 |
| upsert-batch-failure-7 | Database.upsert_many | hylix | 32 | reference | 1,747,304 | 1,926,311 | +179,007 |
| upsert-batch-failure-7 | Database.upsert_many | minima | 32 | reference | 1,182,935 | 1,182,493 | -442 |
| upsert-batch-failure-7 | Database.upsert_many | nyxus | 32 | flat | 1,002,002 | 1,005,256 | +3,254 |
| upsert-batch-suffix | Database.upsert_many | hylix | 32 | flat | 1,381,067 | 1,561,167 | +180,100 |
| upsert-batch-suffix | Database.upsert_many | minima | 32 | reference | 1,147,608 | 1,145,853 | -1,755 |
| upsert-batch-suffix | Database.upsert_many | nyxus | 32 | reference | 981,661 | 982,965 | +1,304 |
| upsert-invalid | Database.upsert | hylix | 32 | reference | 835,346 | 674,134 | -161,212 |
| upsert-invalid | Database.upsert | minima | 32 | reference | 505,907 | 505,906 | -1 |
| upsert-invalid | Database.upsert | nyxus | 32 | reference | 504,707 | 504,655 | -52 |
| upsert-missing | Database.upsert | hylix | 32 | reference | 905,333 | 1,067,920 | +162,587 |
| upsert-missing | Database.upsert | minima | 32 | reference | 998,504 | 998,357 | -147 |
| upsert-missing | Database.upsert | nyxus | 32 | reference | 839,385 | 839,619 | +234 |
| upsert-same | Database.upsert | hylix | 32 | reference | 840,676 | 1,003,159 | +162,483 |
| upsert-same | Database.upsert | minima | 32 | reference | 667,785 | 667,674 | -111 |
| upsert-same | Database.upsert | nyxus | 32 | reference | 505,220 | 505,592 | +372 |
| upsert-score-only | Database.upsert | hylix | 32 | reference | 869,971 | 1,032,493 | +162,522 |
| upsert-score-only | Database.upsert | hylix | 1024 | reference | 1,838,456 | 2,000,978 | +162,522 |
| upsert-score-only | Database.upsert | minima | 32 | reference | 669,255 | 669,179 | -76 |
| upsert-score-only | Database.upsert | minima | 1024 | reference | 1,149,807 | 1,149,731 | -76 |
| upsert-score-only | Database.upsert | nyxus | 32 | reference | 506,690 | 507,097 | +407 |
| upsert-score-only | Database.upsert | nyxus | 1024 | reference | 987,242 | 987,649 | +407 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 685,030 | 659,218 | -25,812 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 1024 | flat | 4,389,997 | 3,642,597 | -747,400 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 650,504 | 633,728 | -16,776 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 1024 | reference | 3,111,433 | 2,577,259 | -534,174 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 430,564 | 427,831 | -2,733 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 1024 | reference | 1,118,287 | 1,029,676 | -88,611 |
| visit-bounded | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 623,675 | 617,014 | -6,661 |
| visit-bounded | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 600,468 | 596,719 | -3,749 |
| visit-bounded | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 427,228 | 426,647 | -581 |
| visit-empty | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 935,009 | 933,647 | -1,362 |
| visit-empty | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 423,179 | 423,119 | -60 |
| visit-empty | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 423,027 | 423,078 | +51 |
| visit-filter | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 657,439 | 641,131 | -16,308 |
| visit-filter | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 628,611 | 618,267 | -10,344 |
| visit-filter | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 431,169 | 429,696 | -1,473 |
| visit-mapper-first | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 600,363 | 598,529 | -1,834 |
| visit-mapper-first | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 504,836 | 504,547 | -289 |
| visit-mapper-first | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 422,900 | 423,076 | +176 |
| visit-mapper-third | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 605,643 | 602,281 | -3,362 |
| visit-mapper-third | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 588,968 | 587,639 | -1,329 |
| visit-mapper-third | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 423,296 | 423,302 | +6 |
| visit-prefix | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 619,271 | 612,001 | -7,270 |
| visit-prefix | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 600,412 | 596,399 | -4,013 |
| visit-prefix | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 425,406 | 424,894 | -512 |
| visit-zero | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 589,528 | 589,228 | -300 |
| visit-zero | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 422,620 | 422,957 | +337 |
| visit-zero | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 422,627 | 422,949 | +322 |

The reference is selected per measured point by executed instructions, including page charges. Upgrade management/compilation debits are excluded from that column and shown separately below. The selected layout need not minimize compilation or total debit. Gaps include validation, ownership/layout and coordination; they are not all generic-dispatch cost.

### Upgrade execution and management debits

All instruction columns below retain the same selected direct layout. Management is total execution debit minus finished replicated execution, not a second addition of page costs. Cold/warm compilation differs; totals are observed charges, not a migration-scaling estimate.

| Case | Engine | N | Direct executed | Direct management | Direct total | Ashroot executed | Ashroot management | Ashroot total |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| migration-12 | hylix | 32 | 19,776,398 | 3,695,150,000 | 3,714,926,398 | 43,457,324 | 8,426,378,000 | 8,469,835,324 |
| migration-12 | nyxus | 32 | 35,097,946 | 3,624,938,000 | 3,660,035,946 | 125,279,869 | 8,079,230,000 | 8,204,509,869 |
| migration-20 | hylix | 32 | 20,822,135 | 56,751,500 | 77,573,635 | 42,906,465 | 104,063,780 | 146,970,245 |
| migration-20 | hylix | 1024 | 91,428,302 | 56,751,500 | 148,179,802 | 114,566,503 | 104,063,780 | 218,630,283 |
| migration-20 | minima | 32 | 41,071,887 | 3,673,598,000 | 3,714,669,887 | 166,679,054 | 8,299,778,000 | 8,466,457,054 |
| migration-20 | minima | 1024 | 76,652,105 | 56,535,980 | 133,188,085 | 201,874,051 | 102,797,780 | 304,671,831 |
| migration-20 | nyxus | 32 | 35,495,972 | 56,049,380 | 91,545,352 | 125,404,231 | 100,592,300 | 225,996,531 |
| migration-20 | nyxus | 1024 | 69,356,241 | 56,049,380 | 125,405,621 | 159,555,287 | 100,592,300 | 260,147,587 |
| migration-21 | hylix | 32 | 19,553,146 | 56,751,500 | 76,304,646 | 44,057,008 | 104,063,780 | 148,120,788 |
| migration-21 | hylix | 1024 | 28,271,098 | 56,751,500 | 85,022,598 | 142,924,791 | 104,063,780 | 246,988,571 |
| migration-21 | minima | 32 | 40,848,542 | 56,535,980 | 97,384,522 | 166,738,222 | 102,797,780 | 269,536,002 |
| migration-21 | minima | 1024 | 45,886,151 | 56,535,980 | 102,422,131 | 192,403,666 | 102,797,780 | 295,201,446 |
| migration-21 | nyxus | 32 | 35,103,175 | 56,049,380 | 91,152,555 | 125,270,556 | 100,592,300 | 225,862,856 |
| migration-21 | nyxus | 1024 | 38,503,513 | 56,049,380 | 94,552,893 | 148,879,706 | 100,592,300 | 249,472,006 |
| migration-22 | hylix | 32 | 19,553,146 | 56,751,500 | 76,304,646 | 43,225,096 | 104,063,780 | 147,288,876 |
| migration-22 | hylix | 1024 | 28,271,098 | 56,751,500 | 85,022,598 | 121,396,666 | 104,063,780 | 225,460,446 |
| migration-22 | minima | 32 | 40,848,670 | 56,535,980 | 97,384,650 | 166,738,440 | 102,797,780 | 269,536,220 |
| migration-22 | minima | 1024 | 45,890,247 | 56,535,980 | 102,426,227 | 192,411,820 | 102,797,780 | 295,209,600 |
| migration-22 | nyxus | 32 | 35,103,303 | 56,049,380 | 91,152,683 | 125,284,249 | 100,592,300 | 225,876,549 |
| migration-22 | nyxus | 1024 | 38,507,609 | 56,049,380 | 94,556,989 | 147,904,088 | 100,592,300 | 248,496,388 |
| migration-23 | hylix | 32 | 19,398,677 | 56,751,500 | 76,150,177 | 41,539,269 | 104,063,780 | 145,603,049 |
| migration-23 | minima | 32 | 40,508,477 | 56,535,980 | 97,044,457 | 166,118,387 | 102,797,780 | 268,916,167 |
| migration-23 | nyxus | 32 | 35,060,499 | 56,049,380 | 91,109,879 | 124,965,995 | 100,592,300 | 225,558,295 |
| migration-24 | hylix | 32 | 21,052,568 | 56,751,500 | 77,804,068 | 44,365,271 | 104,063,780 | 148,429,051 |
| migration-24 | hylix | 1024 | 96,002,255 | 56,751,500 | 152,753,755 | 160,995,378 | 104,063,780 | 265,059,158 |
| migration-24 | minima | 32 | 41,100,030 | 56,535,980 | 97,636,010 | 167,132,703 | 102,797,780 | 269,930,483 |
| migration-24 | minima | 1024 | 77,837,052 | 56,535,980 | 134,373,032 | 212,166,422 | 102,797,780 | 314,964,202 |
| migration-24 | nyxus | 32 | 35,505,301 | 56,049,380 | 91,554,681 | 125,494,503 | 100,592,300 | 226,086,803 |
| migration-24 | nyxus | 1024 | 70,399,726 | 56,049,380 | 126,449,106 | 165,402,137 | 100,592,300 | 265,994,437 |
| migration-26 | hylix | 32 | 20,000,513 | 56,751,500 | 76,752,013 | 42,151,929 | 104,063,780 | 146,215,709 |
| migration-26 | minima | 32 | 40,941,912 | 56,535,980 | 97,477,892 | 166,576,783 | 102,797,780 | 269,374,563 |
| migration-26 | nyxus | 32 | 35,300,040 | 56,049,380 | 91,349,420 | 125,216,980 | 100,592,300 | 225,809,280 |
| migration-bad-final-parent | hylix | 32 | 18,318,981 | 56,751,500 | 75,070,481 | 35,122,226 | 104,063,780 | 139,186,006 |
| migration-bad-final-parent | hylix | 1024 | 106,775,445 | 56,751,500 | 163,526,945 | 143,345,487 | 104,063,780 | 247,409,267 |
| migration-bad-final-parent | minima | 32 | 29,054,950 | 56,535,980 | 85,590,930 | 122,950,330 | 102,797,780 | 225,748,110 |
| migration-bad-final-parent | minima | 1024 | 72,744,007 | 56,535,980 | 129,279,987 | 165,324,376 | 102,797,780 | 268,122,156 |
| migration-bad-final-parent | nyxus | 32 | 25,221,727 | 56,049,380 | 81,271,107 | 93,127,745 | 100,592,300 | 193,720,045 |
| migration-bad-final-parent | nyxus | 1024 | 63,515,578 | 56,049,380 | 119,564,958 | 132,210,194 | 100,592,300 | 232,802,494 |
| migration-late-trap | hylix | 32 | 17,541,240 | 56,751,500 | 74,292,740 | 38,266,992 | 104,063,780 | 142,330,772 |
| migration-late-trap | hylix | 1024 | 26,259,192 | 56,751,500 | 83,010,692 | 137,134,775 | 104,063,780 | 241,198,555 |
| migration-late-trap | minima | 32 | 34,621,764 | 56,535,980 | 91,157,744 | 144,368,066 | 102,797,780 | 247,165,846 |
| migration-late-trap | minima | 1024 | 39,659,373 | 56,535,980 | 96,195,353 | 170,033,510 | 102,797,780 | 272,831,290 |
| migration-late-trap | nyxus | 32 | 29,763,042 | 56,049,380 | 85,812,422 | 108,511,205 | 100,592,300 | 209,103,505 |
| migration-late-trap | nyxus | 1024 | 33,163,380 | 56,049,380 | 89,212,760 | 132,120,355 | 100,592,300 | 232,712,655 |
| migration-mapper-refusal | hylix | 32 | 16,296,519 | 56,751,500 | 73,048,019 | 30,222,935 | 104,063,780 | 134,286,715 |
| migration-mapper-refusal | hylix | 1024 | 16,443,563 | 56,751,500 | 73,195,063 | 30,361,404 | 104,063,780 | 134,425,184 |
| migration-mapper-refusal | minima | 32 | 28,074,475 | 56,535,980 | 84,610,455 | 99,735,170 | 102,797,780 | 202,532,950 |
| migration-mapper-refusal | minima | 1024 | 29,209,001 | 56,535,980 | 85,744,981 | 100,870,418 | 102,797,780 | 203,668,198 |
| migration-mapper-refusal | nyxus | 32 | 24,711,120 | 56,049,380 | 80,760,500 | 74,972,196 | 100,592,300 | 175,564,496 |
| migration-mapper-refusal | nyxus | 1024 | 26,306,924 | 56,049,380 | 82,356,304 | 76,452,278 | 100,592,300 | 177,044,578 |

### Same-image prepared compositions

| API case | Prepared component | Engine | Image role | N | API minus component instructions |
| --- | --- | --- | --- | ---: | ---: |
| insert-table-0 | component-primary | nyxus | ashroot | 32 | +290 |
| insert-table-0 | component-primary | nyxus | ashroot | 1024 | +254 |
| insert-table-2 | component-composed-five | nyxus | ashroot | 32 | +756 |
| insert-table-2 | component-composed-five | nyxus | ashroot | 1024 | +720 |
| insert-four-minimum | component-composed-five | nyxus | ashroot | 32 | +756 |
| insert-table-0 | component-primary | hylix | ashroot | 32 | +164,748 |
| insert-table-0 | component-primary | hylix | ashroot | 1024 | +165,747 |
| insert-table-2 | component-composed-five | hylix | ashroot | 32 | +165,391 |
| insert-table-2 | component-composed-five | hylix | ashroot | 1024 | +242,962 |
| insert-four-minimum | component-composed-five | hylix | ashroot | 32 | +165,391 |
| insert-table-0 | component-primary | minima | ashroot | 32 | +327 |
| insert-table-0 | component-primary | minima | ashroot | 1024 | +363 |
| insert-table-2 | component-composed-five | minima | ashroot | 32 | +730 |
| insert-table-2 | component-composed-five | minima | ashroot | 1024 | +766 |
| insert-four-minimum | component-composed-five | minima | ashroot | 32 | +730 |
| insert-table-0 | component-primary | nyxus | reference | 32 | +215 |
| insert-table-0 | component-primary | nyxus | reference | 1024 | +179 |
| insert-table-2 | component-composed-five | nyxus | reference | 32 | +536 |
| insert-table-2 | component-composed-five | nyxus | reference | 1024 | +536 |
| insert-four-minimum | component-composed-five | nyxus | reference | 32 | +536 |
| insert-table-0 | component-primary | nyxus | flat | 32 | +215 |
| insert-table-0 | component-primary | nyxus | flat | 1024 | +179 |
| insert-table-2 | component-composed-five | nyxus | flat | 32 | +536 |
| insert-table-2 | component-composed-five | nyxus | flat | 1024 | +536 |
| insert-four-minimum | component-composed-five | nyxus | flat | 32 | +536 |
| insert-table-0 | component-primary | hylix | reference | 32 | +2,197 |
| insert-table-0 | component-primary | hylix | reference | 1024 | +3,196 |
| insert-table-2 | component-composed-five | hylix | reference | 32 | +2,295 |
| insert-table-2 | component-composed-five | hylix | reference | 1024 | +79,791 |
| insert-four-minimum | component-composed-five | hylix | reference | 32 | +2,295 |
| insert-table-0 | component-primary | hylix | flat | 32 | +26,278 |
| insert-table-0 | component-primary | hylix | flat | 1024 | +28,019 |
| insert-table-2 | component-composed-five | hylix | flat | 32 | +18,892 |
| insert-table-2 | component-composed-five | hylix | flat | 1024 | +26,884 |
| insert-four-minimum | component-composed-five | hylix | flat | 32 | +18,892 |
| insert-table-0 | component-primary | minima | reference | 32 | +133 |
| insert-table-0 | component-primary | minima | reference | 1024 | +169 |
| insert-table-2 | component-composed-five | minima | reference | 32 | +779 |
| insert-table-2 | component-composed-five | minima | reference | 1024 | +815 |
| insert-four-minimum | component-composed-five | minima | reference | 32 | +779 |
| insert-table-0 | component-primary | minima | flat | 32 | +133 |
| insert-table-0 | component-primary | minima | flat | 1024 | +169 |
| insert-table-2 | component-composed-five | minima | flat | 32 | +779 |
| insert-table-2 | component-composed-five | minima | flat | 1024 | +815 |
| insert-four-minimum | component-composed-five | minima | flat | 32 | +779 |

Components measure prepared structural work inside the same image; they are separate from the complete integrity reference. Individual primary and Set samples are never summed. The one-index composed control is unavailable.

Every measured point includes a logical cost contract in report.json. Exact row installations and per-step index-entry deltas are derived independently; traps and conditional guards receive no invented universal count.

## optimized

Coverage: PASS; 0 unrun/failed cells.

| Case | API | Engine | N | Best direct layout | Direct executed instructions | Ashroot executed instructions | Delta |
| --- | --- | --- | ---: | --- | ---: | ---: | ---: |
| atomic-explicit-trap | Database.atomic | hylix | 32 | flat | 983,897 | 1,074,096 | +90,199 |
| atomic-explicit-trap | Database.atomic | minima | 32 | reference | 1,105,483 | 1,037,707 | -67,776 |
| atomic-explicit-trap | Database.atomic | nyxus | 32 | reference | 865,054 | 877,643 | +12,589 |
| atomic-factory-trap | Database.atomic | hylix | 32 | reference | 908,690 | 1,004,669 | +95,979 |
| atomic-factory-trap | Database.atomic | minima | 32 | reference | 1,094,553 | 1,027,266 | -67,287 |
| atomic-factory-trap | Database.atomic | nyxus | 32 | reference | 855,206 | 867,938 | +12,732 |
| atomic-late-refusal | Database.atomic | hylix | 32 | flat | 928,877 | 1,010,569 | +81,692 |
| atomic-late-refusal | Database.atomic | minima | 32 | reference | 1,018,922 | 1,029,166 | +10,244 |
| atomic-late-refusal | Database.atomic | nyxus | 32 | reference | 859,124 | 869,291 | +10,167 |
| atomic-success | Database.atomic | hylix | 32 | reference | 1,060,605 | 1,146,488 | +85,883 |
| atomic-success | Database.atomic | minima | 32 | reference | 1,019,188 | 1,018,806 | -382 |
| atomic-success | Database.atomic | nyxus | 32 | reference | 858,974 | 859,263 | +289 |
| bind-full-world | Database.bind | hylix | 32 | flat | 342,485 | 2,179,544 | +1,837,059 |
| bind-full-world | Database.bind | minima | 32 | flat | 502,224 | 15,994,572 | +15,492,348 |
| bind-full-world | Database.bind | nyxus | 32 | flat | 261,782 | 11,713,469 | +11,451,687 |
| clear-all | Database.clear_all | hylix | 32 | flat | 1,093,715 | 1,186,273 | +92,558 |
| clear-all | Database.clear_all | hylix | 1024 | flat | 9,243,920 | 9,643,871 | +399,951 |
| clear-all | Database.clear_all | minima | 32 | flat | 962,279 | 895,535 | -66,744 |
| clear-all | Database.clear_all | minima | 1024 | flat | 2,260,272 | 2,193,306 | -66,966 |
| clear-all | Database.clear_all | nyxus | 32 | reference | 767,766 | 766,870 | -896 |
| clear-all | Database.clear_all | nyxus | 1024 | reference | 2,411,876 | 2,410,980 | -896 |
| clear-all-bound-bytes | Database.clear_all | hylix | 32 | flat | 691,870 | 750,803 | +58,933 |
| clear-all-bound-bytes | Database.clear_all | minima | 32 | reference | 505,201 | 424,869 | -80,332 |
| clear-all-bound-bytes | Database.clear_all | nyxus | 32 | reference | 425,399 | 425,043 | -356 |
| clear-all-bound-rows | Database.clear_all | hylix | 32 | flat | 691,929 | 750,862 | +58,933 |
| clear-all-bound-rows | Database.clear_all | minima | 32 | reference | 505,260 | 424,928 | -80,332 |
| clear-all-bound-rows | Database.clear_all | nyxus | 32 | reference | 425,458 | 425,102 | -356 |
| clear-all-empty | Database.clear_all | hylix | 32 | flat | 1,139,873 | 1,312,477 | +172,604 |
| clear-all-empty | Database.clear_all | minima | 32 | reference | 625,314 | 558,195 | -67,119 |
| clear-all-empty | Database.clear_all | nyxus | 32 | reference | 429,711 | 428,815 | -896 |
| clear-all-zero-bytes | Database.clear_all | hylix | 32 | reference | 342,340 | 502,591 | +160,251 |
| clear-all-zero-bytes | Database.clear_all | minima | 32 | reference | 261,643 | 421,883 | +160,240 |
| clear-all-zero-bytes | Database.clear_all | nyxus | 32 | reference | 261,637 | 421,888 | +160,251 |
| clear-all-zero-rows | Database.clear_all | hylix | 32 | reference | 342,402 | 502,652 | +160,250 |
| clear-all-zero-rows | Database.clear_all | minima | 32 | reference | 261,705 | 421,944 | +160,239 |
| clear-all-zero-rows | Database.clear_all | nyxus | 32 | reference | 261,699 | 421,949 | +160,250 |
| clear-table | Database.clear_table | hylix | 32 | reference | 965,229 | 2,382,791 | +1,417,562 |
| clear-table | Database.clear_table | hylix | 1024 | flat | 9,142,110 | 123,172,427 | +114,030,317 |
| clear-table | Database.clear_table | minima | 32 | flat | 841,517 | 1,394,860 | +553,343 |
| clear-table | Database.clear_table | minima | 1024 | flat | 2,139,510 | 19,756,428 | +17,616,918 |
| clear-table | Database.clear_table | nyxus | 32 | flat | 760,330 | 1,153,537 | +393,207 |
| clear-table | Database.clear_table | nyxus | 1024 | flat | 2,403,459 | 16,984,107 | +14,580,648 |
| clear-table-bound-bytes | Database.clear_table | hylix | 32 | reference | 830,331 | 588,453 | -241,878 |
| clear-table-bound-bytes | Database.clear_table | minima | 32 | reference | 421,943 | 422,193 | +250 |
| clear-table-bound-bytes | Database.clear_table | nyxus | 32 | reference | 421,935 | 422,158 | +223 |
| clear-table-bound-rows | Database.clear_table | hylix | 32 | reference | 830,390 | 588,519 | -241,871 |
| clear-table-bound-rows | Database.clear_table | minima | 32 | reference | 422,002 | 422,259 | +257 |
| clear-table-bound-rows | Database.clear_table | nyxus | 32 | reference | 421,994 | 422,224 | +230 |
| clear-table-empty | Database.clear_table | hylix | 32 | reference | 1,095,401 | 939,542 | -155,859 |
| clear-table-empty | Database.clear_table | minima | 32 | reference | 422,357 | 427,571 | +5,214 |
| clear-table-empty | Database.clear_table | nyxus | 32 | reference | 422,351 | 429,064 | +6,713 |
| clear-table-zero-bytes | Database.clear_table | hylix | 32 | reference | 342,408 | 588,453 | +246,045 |
| clear-table-zero-bytes | Database.clear_table | minima | 32 | reference | 261,713 | 422,193 | +160,480 |
| clear-table-zero-bytes | Database.clear_table | nyxus | 32 | reference | 261,705 | 422,158 | +160,453 |
| clear-table-zero-edges | Database.clear_table | hylix | 32 | reference | 342,435 | 642,000 | +299,565 |
| clear-table-zero-edges | Database.clear_table | minima | 32 | reference | 261,740 | 506,597 | +244,857 |
| clear-table-zero-edges | Database.clear_table | nyxus | 32 | reference | 261,732 | 506,452 | +244,720 |
| clear-table-zero-rows | Database.clear_table | hylix | 32 | reference | 342,460 | 588,519 | +246,059 |
| clear-table-zero-rows | Database.clear_table | minima | 32 | reference | 261,765 | 422,259 | +160,494 |
| clear-table-zero-rows | Database.clear_table | nyxus | 32 | reference | 261,757 | 422,224 | +160,467 |
| composite-range | IndexView.entries, Composite | hylix | 32 | reference | 609,963 | 614,934 | +4,971 |
| composite-range | IndexView.entries, Composite | minima | 32 | reference | 427,169 | 429,361 | +2,192 |
| composite-range | IndexView.entries, Composite | nyxus | 32 | reference | 426,530 | 429,359 | +2,829 |
| create-attach-bind | Database.create | hylix | 32 | flat | 1,272,542 | 7,482,311 | +6,209,769 |
| create-attach-bind | Database.create | minima | 32 | flat | 966,924 | 48,797,614 | +47,830,690 |
| create-attach-bind | Database.create | nyxus | 32 | flat | 831,509 | 35,549,040 | +34,717,531 |
| custom-query | TableRead.query, Definition.query | hylix | 32 | reference | 586,536 | 586,164 | -372 |
| custom-query | TableRead.query, Definition.query | minima | 32 | reference | 422,522 | 422,146 | -376 |
| custom-query | TableRead.query, Definition.query | nyxus | 32 | reference | 422,529 | 422,154 | -375 |
| db-contains-hit | Database.contains_key | hylix | 32 | reference | 590,601 | 590,764 | +163 |
| db-contains-hit | Database.contains_key | hylix | 1024 | reference | 674,024 | 674,189 | +165 |
| db-contains-hit | Database.contains_key | minima | 32 | reference | 503,187 | 503,364 | +177 |
| db-contains-hit | Database.contains_key | minima | 1024 | reference | 583,303 | 583,480 | +177 |
| db-contains-hit | Database.contains_key | nyxus | 32 | reference | 422,658 | 422,799 | +141 |
| db-contains-hit | Database.contains_key | nyxus | 1024 | reference | 502,776 | 502,911 | +135 |
| db-contains-miss | Database.contains_key | hylix | 32 | reference | 590,687 | 590,850 | +163 |
| db-contains-miss | Database.contains_key | minima | 32 | reference | 423,255 | 423,408 | +153 |
| db-contains-miss | Database.contains_key | nyxus | 32 | reference | 423,161 | 423,302 | +141 |
| db-with-row-hit | Database.with_row | hylix | 32 | reference | 592,401 | 592,523 | +122 |
| db-with-row-hit | Database.with_row | hylix | 1024 | reference | 675,840 | 675,962 | +122 |
| db-with-row-hit | Database.with_row | minima | 32 | reference | 504,762 | 504,910 | +148 |
| db-with-row-hit | Database.with_row | minima | 1024 | reference | 584,878 | 585,026 | +148 |
| db-with-row-hit | Database.with_row | nyxus | 32 | reference | 423,404 | 423,562 | +158 |
| db-with-row-hit | Database.with_row | nyxus | 1024 | reference | 503,526 | 503,684 | +158 |
| db-with-row-miss | Database.with_row | hylix | 32 | reference | 591,537 | 591,671 | +134 |
| db-with-row-miss | Database.with_row | minima | 32 | reference | 423,967 | 424,133 | +166 |
| db-with-row-miss | Database.with_row | nyxus | 32 | reference | 423,990 | 424,148 | +158 |
| descending-tie-order | TableRead.index_rows, Descending | hylix | 32 | reference | 600,727 | 603,844 | +3,117 |
| descending-tie-order | TableRead.index_rows, Descending | minima | 32 | reference | 589,644 | 591,565 | +1,921 |
| descending-tie-order | TableRead.index_rows, Descending | nyxus | 32 | reference | 425,408 | 427,119 | +1,711 |
| empty-nonempty | TableRead.is_empty | hylix | 32 | reference | 588,824 | 589,231 | +407 |
| empty-nonempty | TableRead.is_empty | hylix | 1024 | reference | 588,522 | 588,929 | +407 |
| empty-nonempty | TableRead.is_empty | minima | 32 | reference | 422,540 | 422,960 | +420 |
| empty-nonempty | TableRead.is_empty | minima | 1024 | reference | 422,540 | 422,960 | +420 |
| empty-nonempty | TableRead.is_empty | nyxus | 32 | reference | 422,547 | 422,952 | +405 |
| empty-nonempty | TableRead.is_empty | nyxus | 1024 | reference | 422,547 | 422,952 | +405 |
| empty-zero | TableRead.is_empty | hylix | 32 | reference | 932,957 | 933,364 | +407 |
| empty-zero | TableRead.is_empty | minima | 32 | reference | 422,540 | 422,960 | +420 |
| empty-zero | TableRead.is_empty | nyxus | 32 | reference | 422,547 | 422,952 | +405 |
| entries-bounds | IndexView.entries, Iterator.next | hylix | 32 | reference | 602,738 | 605,165 | +2,427 |
| entries-bounds | IndexView.entries, Iterator.next | minima | 32 | reference | 425,943 | 426,965 | +1,022 |
| entries-bounds | IndexView.entries, Iterator.next | nyxus | 32 | reference | 425,864 | 426,965 | +1,101 |
| entries-country-after | IndexView.entries, Iterator.next | hylix | 32 | reference | 606,738 | 609,160 | +2,422 |
| entries-country-after | IndexView.entries, Iterator.next | minima | 32 | reference | 426,872 | 427,870 | +998 |
| entries-country-after | IndexView.entries, Iterator.next | nyxus | 32 | reference | 426,793 | 427,870 | +1,077 |
| entries-empty | IndexView.entries, Iterator.next | hylix | 32 | reference | 933,263 | 935,636 | +2,373 |
| entries-empty | IndexView.entries, Iterator.next | minima | 32 | reference | 422,704 | 423,966 | +1,262 |
| entries-empty | IndexView.entries, Iterator.next | nyxus | 32 | reference | 422,713 | 423,966 | +1,253 |
| entries-hint-exhausted | IndexView.entries, Iterator.size_hint | hylix | 32 | reference | 937,570 | 936,705 | -865 |
| entries-hint-exhausted | IndexView.entries, Iterator.size_hint | minima | 32 | reference | 504,629 | 505,136 | +507 |
| entries-hint-exhausted | IndexView.entries, Iterator.size_hint | nyxus | 32 | reference | 505,780 | 506,278 | +498 |
| entries-hint-filter | IndexView.entries, Iterator.size_hint | hylix | 32 | reference | 601,589 | 600,764 | -825 |
| entries-hint-filter | IndexView.entries, Iterator.size_hint | minima | 32 | reference | 506,084 | 506,623 | +539 |
| entries-hint-filter | IndexView.entries, Iterator.size_hint | nyxus | 32 | reference | 507,235 | 507,765 | +530 |
| entries-hint-initial | IndexView.entries, Iterator.size_hint | hylix | 32 | reference | 591,954 | 597,627 | +5,673 |
| entries-hint-initial | IndexView.entries, Iterator.size_hint | minima | 32 | reference | 504,302 | 505,257 | +955 |
| entries-hint-initial | IndexView.entries, Iterator.size_hint | nyxus | 32 | reference | 505,453 | 506,399 | +946 |
| entries-hint-partial | IndexView.entries, Iterator.size_hint | hylix | 32 | reference | 601,589 | 600,764 | -825 |
| entries-hint-partial | IndexView.entries, Iterator.size_hint | minima | 32 | reference | 506,084 | 506,623 | +539 |
| entries-hint-partial | IndexView.entries, Iterator.size_hint | nyxus | 32 | reference | 507,235 | 507,765 | +530 |
| entries-score | IndexView.entries, Iterator.next | hylix | 32 | reference | 625,128 | 629,143 | +4,015 |
| entries-score | IndexView.entries, Iterator.next | hylix | 1024 | reference | 1,017,190 | 1,024,306 | +7,116 |
| entries-score | IndexView.entries, Iterator.next | minima | 32 | reference | 430,355 | 431,178 | +823 |
| entries-score | IndexView.entries, Iterator.next | minima | 1024 | reference | 764,896 | 764,522 | -374 |
| entries-score | IndexView.entries, Iterator.next | nyxus | 32 | reference | 430,012 | 431,178 | +1,166 |
| entries-score | IndexView.entries, Iterator.next | nyxus | 1024 | reference | 843,805 | 844,522 | +717 |
| entries-text | IndexView.entries, Iterator.next | hylix | 32 | reference | 624,183 | 631,657 | +7,474 |
| entries-text | IndexView.entries, Iterator.next | minima | 32 | reference | 432,987 | 433,298 | +311 |
| entries-text | IndexView.entries, Iterator.next | nyxus | 32 | reference | 432,820 | 433,296 | +476 |
| entries-zero | IndexView.entries, Iterator.next | hylix | 32 | reference | 588,810 | 596,349 | +7,539 |
| entries-zero | IndexView.entries, Iterator.next | minima | 32 | reference | 422,526 | 423,877 | +1,351 |
| entries-zero | IndexView.entries, Iterator.next | nyxus | 32 | reference | 422,533 | 423,877 | +1,344 |
| frame-hit |  | hylix | 32 | reference | 342,479 | 342,616 | +137 |
| frame-hit |  | hylix | 1024 | reference | 342,479 | 342,616 | +137 |
| frame-hit |  | minima | 32 | reference | 261,780 | 261,905 | +125 |
| frame-hit |  | minima | 1024 | reference | 261,780 | 261,905 | +125 |
| frame-hit |  | nyxus | 32 | reference | 261,776 | 261,913 | +137 |
| frame-hit |  | nyxus | 1024 | reference | 261,776 | 261,913 | +137 |
| index-empty | IndexView.is_empty | hylix | 32 | reference | 588,839 | 588,949 | +110 |
| index-empty | IndexView.is_empty | hylix | 1024 | reference | 588,537 | 588,647 | +110 |
| index-empty | IndexView.is_empty | minima | 32 | reference | 422,555 | 422,670 | +115 |
| index-empty | IndexView.is_empty | minima | 1024 | reference | 422,555 | 422,670 | +115 |
| index-empty | IndexView.is_empty | nyxus | 32 | reference | 422,562 | 422,670 | +108 |
| index-empty | IndexView.is_empty | nyxus | 1024 | reference | 422,562 | 422,670 | +108 |
| index-empty-zero | IndexView.is_empty | hylix | 32 | reference | 932,972 | 933,082 | +110 |
| index-empty-zero | IndexView.is_empty | minima | 32 | reference | 422,555 | 422,670 | +115 |
| index-empty-zero | IndexView.is_empty | nyxus | 32 | reference | 422,562 | 422,670 | +108 |
| index-first-hit | IndexView.first | hylix | 32 | reference | 596,594 | 596,663 | +69 |
| index-first-hit | IndexView.first | minima | 32 | reference | 424,317 | 424,389 | +72 |
| index-first-hit | IndexView.first | nyxus | 32 | reference | 424,324 | 424,391 | +67 |
| index-first-miss | IndexView.first | hylix | 32 | reference | 596,245 | 596,320 | +75 |
| index-first-miss | IndexView.first | minima | 32 | reference | 423,489 | 423,567 | +78 |
| index-first-miss | IndexView.first | nyxus | 32 | reference | 423,496 | 423,569 | +73 |
| index-first-name | IndexView.first | hylix | 32 | reference | 606,789 | 606,875 | +86 |
| index-first-name | IndexView.first | minima | 32 | reference | 510,023 | 510,114 | +91 |
| index-first-name | IndexView.first | nyxus | 32 | reference | 510,263 | 510,345 | +82 |
| index-length | IndexView.len | hylix | 32 | reference | 588,837 | 588,947 | +110 |
| index-length | IndexView.len | hylix | 1024 | reference | 588,735 | 588,845 | +110 |
| index-length | IndexView.len | minima | 32 | reference | 422,553 | 422,666 | +113 |
| index-length | IndexView.len | minima | 1024 | reference | 422,753 | 422,866 | +113 |
| index-length | IndexView.len | nyxus | 32 | reference | 422,560 | 422,666 | +106 |
| index-length | IndexView.len | nyxus | 1024 | reference | 422,760 | 422,866 | +106 |
| index-length-zero | IndexView.len | hylix | 32 | reference | 932,970 | 933,080 | +110 |
| index-length-zero | IndexView.len | minima | 32 | reference | 422,553 | 422,666 | +113 |
| index-length-zero | IndexView.len | nyxus | 32 | reference | 422,560 | 422,666 | +106 |
| index-rows-bounds | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 625,220 | 628,154 | +2,934 |
| index-rows-bounds | TableRead.index_rows, Iterator.next | minima | 32 | reference | 599,668 | 601,737 | +2,069 |
| index-rows-bounds | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 428,589 | 430,086 | +1,497 |
| index-rows-country-after | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 629,617 | 632,546 | +2,929 |
| index-rows-country-after | TableRead.index_rows, Iterator.next | minima | 32 | reference | 599,857 | 601,902 | +2,045 |
| index-rows-country-after | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 428,778 | 430,251 | +1,473 |
| index-rows-empty | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 933,263 | 935,678 | +2,415 |
| index-rows-empty | TableRead.index_rows, Iterator.next | minima | 32 | reference | 422,704 | 424,061 | +1,357 |
| index-rows-empty | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 422,713 | 423,987 | +1,274 |
| index-rows-score | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 714,650 | 720,531 | +5,881 |
| index-rows-score | TableRead.index_rows, Iterator.next | hylix | 1024 | reference | 2,098,322 | 2,111,189 | +12,867 |
| index-rows-score | TableRead.index_rows, Iterator.next | minima | 32 | reference | 644,054 | 648,908 | +4,854 |
| index-rows-score | TableRead.index_rows, Iterator.next | minima | 1024 | reference | 1,199,547 | 1,211,536 | +11,989 |
| index-rows-score | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 439,711 | 442,370 | +2,659 |
| index-rows-score | TableRead.index_rows, Iterator.next | nyxus | 1024 | reference | 980,956 | 986,301 | +5,345 |
| index-rows-text | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 664,495 | 671,961 | +7,466 |
| index-rows-text | TableRead.index_rows, Iterator.next | minima | 32 | reference | 613,945 | 615,623 | +1,678 |
| index-rows-text | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 431,778 | 432,292 | +514 |
| index-rows-zero | TableRead.index_rows, Iterator.next | hylix | 32 | reference | 588,810 | 596,358 | +7,548 |
| index-rows-zero | TableRead.index_rows, Iterator.next | minima | 32 | reference | 422,526 | 423,892 | +1,366 |
| index-rows-zero | TableRead.index_rows, Iterator.next | nyxus | 32 | reference | 422,533 | 423,890 | +1,357 |
| index-scan-bounds | IndexView.scan, Iterator.next | hylix | 32 | reference | 602,680 | 603,041 | +361 |
| index-scan-bounds | IndexView.scan, Iterator.next | minima | 32 | reference | 425,887 | 506,922 | +81,035 |
| index-scan-bounds | IndexView.scan, Iterator.next | nyxus | 32 | reference | 425,808 | 507,155 | +81,347 |
| index-scan-country-after | IndexView.scan, Iterator.next | hylix | 32 | reference | 606,680 | 607,035 | +355 |
| index-scan-country-after | IndexView.scan, Iterator.next | minima | 32 | reference | 426,816 | 507,829 | +81,013 |
| index-scan-country-after | IndexView.scan, Iterator.next | nyxus | 32 | reference | 426,737 | 508,062 | +81,325 |
| index-scan-empty | IndexView.scan, Iterator.next | hylix | 32 | reference | 933,263 | 936,774 | +3,511 |
| index-scan-empty | IndexView.scan, Iterator.next | minima | 32 | reference | 422,704 | 506,233 | +83,529 |
| index-scan-empty | IndexView.scan, Iterator.next | nyxus | 32 | reference | 422,713 | 506,233 | +83,520 |
| index-scan-score | IndexView.scan, Iterator.next | hylix | 32 | reference | 624,872 | 625,671 | +799 |
| index-scan-score | IndexView.scan, Iterator.next | hylix | 1024 | reference | 1,016,396 | 1,010,005 | -6,391 |
| index-scan-score | IndexView.scan, Iterator.next | minima | 32 | reference | 430,099 | 510,732 | +80,633 |
| index-scan-score | IndexView.scan, Iterator.next | minima | 1024 | reference | 764,104 | 838,555 | +74,451 |
| index-scan-score | IndexView.scan, Iterator.next | nyxus | 32 | reference | 429,756 | 510,732 | +80,976 |
| index-scan-score | IndexView.scan, Iterator.next | nyxus | 1024 | reference | 843,013 | 918,555 | +75,542 |
| index-scan-text | IndexView.scan, Iterator.next | hylix | 32 | reference | 624,061 | 624,544 | +483 |
| index-scan-text | IndexView.scan, Iterator.next | minima | 32 | reference | 432,873 | 513,689 | +80,816 |
| index-scan-text | IndexView.scan, Iterator.next | nyxus | 32 | reference | 432,706 | 513,687 | +80,981 |
| index-scan-zero | IndexView.scan, Iterator.next | hylix | 32 | reference | 588,810 | 589,096 | +286 |
| index-scan-zero | IndexView.scan, Iterator.next | minima | 32 | reference | 422,526 | 422,819 | +293 |
| index-scan-zero | IndexView.scan, Iterator.next | nyxus | 32 | reference | 422,533 | 422,819 | +286 |
| index-view | TableRead.index | hylix | 32 | reference | 588,776 | 588,906 | +130 |
| index-view | TableRead.index | minima | 32 | reference | 422,492 | 422,627 | +135 |
| index-view | TableRead.index | nyxus | 32 | reference | 422,499 | 422,627 | +128 |
| insert-bad-canonical-null | Database.insert | hylix | 32 | reference | 591,021 | 672,527 | +81,506 |
| insert-bad-canonical-null | Database.insert | minima | 32 | flat | 505,061 | 505,363 | +302 |
| insert-bad-canonical-null | Database.insert | nyxus | 32 | reference | 505,057 | 505,262 | +205 |
| insert-batch-0 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 342,695 | 422,827 | +80,132 |
| insert-batch-0 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 261,984 | 261,832 | -152 |
| insert-batch-0 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 261,992 | 261,840 | -152 |
| insert-batch-1 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 907,110 | 1,069,697 | +162,587 |
| insert-batch-1 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,004,355 | 1,004,134 | -221 |
| insert-batch-1 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 845,172 | 845,415 | +243 |
| insert-batch-100 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | flat | 9,172,060 | 9,588,447 | +416,387 |
| insert-batch-100 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 3,074,996 | 3,037,353 | -37,643 |
| insert-batch-100 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | flat | 2,823,137 | 3,226,142 | +403,005 |
| insert-batch-16 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | flat | 2,015,608 | 2,228,829 | +213,221 |
| insert-batch-16 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,279,217 | 1,273,326 | -5,891 |
| insert-batch-16 | Database.insert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 1,105,439 | 1,108,247 | +2,808 |
| insert-batch-failure-0 | Database.insert_many | hylix | 32 | reference | 910,466 | 749,202 | -161,264 |
| insert-batch-failure-0 | Database.insert_many | minima | 32 | reference | 580,034 | 580,206 | +172 |
| insert-batch-failure-0 | Database.insert_many | nyxus | 32 | reference | 579,772 | 579,860 | +88 |
| insert-batch-failure-15 | Database.insert_many | hylix | 32 | flat | 1,945,744 | 2,157,174 | +211,430 |
| insert-batch-failure-15 | Database.insert_many | minima | 32 | reference | 1,268,264 | 1,262,801 | -5,463 |
| insert-batch-failure-15 | Database.insert_many | nyxus | 32 | reference | 1,095,119 | 1,097,772 | +2,653 |
| insert-batch-failure-7 | Database.insert_many | hylix | 32 | flat | 1,384,991 | 1,565,869 | +180,878 |
| insert-batch-failure-7 | Database.insert_many | minima | 32 | reference | 1,148,736 | 1,146,297 | -2,439 |
| insert-batch-failure-7 | Database.insert_many | nyxus | 32 | reference | 982,291 | 983,576 | +1,285 |
| insert-batch-suffix | Database.insert_many | hylix | 32 | flat | 1,381,116 | 1,561,181 | +180,065 |
| insert-batch-suffix | Database.insert_many | minima | 32 | reference | 1,147,643 | 1,145,154 | -2,489 |
| insert-batch-suffix | Database.insert_many | nyxus | 32 | reference | 981,696 | 982,965 | +1,269 |
| insert-duplicate | Database.insert | hylix | 32 | reference | 835,312 | 674,318 | -160,994 |
| insert-duplicate | Database.insert | minima | 32 | reference | 504,843 | 505,056 | +213 |
| insert-duplicate | Database.insert | nyxus | 32 | reference | 504,621 | 504,751 | +130 |
| insert-four-minimum | Database.insert | hylix | 32 | reference | 904,981 | 1,068,024 | +163,043 |
| insert-four-minimum | Database.insert | minima | 32 | reference | 998,874 | 998,765 | -109 |
| insert-four-minimum | Database.insert | nyxus | 32 | reference | 839,755 | 839,982 | +227 |
| insert-invalid-age | Database.insert | hylix | 32 | reference | 834,834 | 674,079 | -160,755 |
| insert-invalid-age | Database.insert | minima | 32 | reference | 505,486 | 505,510 | +24 |
| insert-invalid-age | Database.insert | nyxus | 32 | reference | 505,622 | 505,650 | +28 |
| insert-long-name | Database.insert | hylix | 32 | reference | 343,520 | 423,891 | +80,371 |
| insert-long-name | Database.insert | minima | 32 | reference | 342,812 | 342,810 | -2 |
| insert-long-name | Database.insert | nyxus | 32 | reference | 343,957 | 343,963 | +6 |
| insert-missing-parent | Database.insert | hylix | 32 | reference | 684,310 | 765,811 | +81,501 |
| insert-missing-parent | Database.insert | minima | 32 | flat | 505,459 | 505,728 | +269 |
| insert-missing-parent | Database.insert | nyxus | 32 | reference | 505,430 | 505,574 | +144 |
| insert-self-reference | Database.insert | hylix | 32 | reference | 950,055 | 1,032,397 | +82,342 |
| insert-self-reference | Database.insert | minima | 32 | reference | 989,422 | 990,257 | +835 |
| insert-self-reference | Database.insert | nyxus | 32 | reference | 829,956 | 830,182 | +226 |
| insert-sparse-absent | Database.insert | hylix | 32 | reference | 848,730 | 1,011,290 | +162,560 |
| insert-sparse-absent | Database.insert | minima | 32 | reference | 987,805 | 987,451 | -354 |
| insert-sparse-absent | Database.insert | nyxus | 32 | flat | 828,662 | 828,740 | +78 |
| insert-table-0 | Database.insert | hylix | 32 | reference | 848,349 | 1,010,858 | +162,509 |
| insert-table-0 | Database.insert | hylix | 1024 | reference | 1,331,185 | 1,493,694 | +162,509 |
| insert-table-0 | Database.insert | minima | 32 | reference | 907,266 | 907,398 | +132 |
| insert-table-0 | Database.insert | minima | 1024 | reference | 826,575 | 826,707 | +132 |
| insert-table-0 | Database.insert | nyxus | 32 | reference | 828,557 | 828,639 | +82 |
| insert-table-0 | Database.insert | nyxus | 1024 | reference | 746,076 | 746,158 | +82 |
| insert-table-1 | Database.insert | hylix | 32 | reference | 859,152 | 1,021,722 | +162,570 |
| insert-table-1 | Database.insert | minima | 32 | reference | 988,399 | 988,045 | -354 |
| insert-table-1 | Database.insert | nyxus | 32 | flat | 829,298 | 829,332 | +34 |
| insert-table-10 | Database.insert | hylix | 32 | reference | 860,935 | 1,023,562 | +162,627 |
| insert-table-10 | Database.insert | minima | 32 | reference | 988,555 | 988,251 | -304 |
| insert-table-10 | Database.insert | nyxus | 32 | reference | 829,448 | 829,457 | +9 |
| insert-table-11 | Database.insert | hylix | 32 | reference | 848,406 | 1,010,969 | +162,563 |
| insert-table-11 | Database.insert | minima | 32 | reference | 907,717 | 907,415 | -302 |
| insert-table-11 | Database.insert | nyxus | 32 | reference | 828,643 | 828,656 | +13 |
| insert-table-2 | Database.insert | hylix | 32 | reference | 904,981 | 1,068,024 | +163,043 |
| insert-table-2 | Database.insert | hylix | 1024 | flat | 2,148,263 | 2,448,565 | +300,302 |
| insert-table-2 | Database.insert | minima | 32 | reference | 998,874 | 998,765 | -109 |
| insert-table-2 | Database.insert | minima | 1024 | reference | 1,163,039 | 1,162,930 | -109 |
| insert-table-2 | Database.insert | nyxus | 32 | reference | 839,755 | 839,982 | +227 |
| insert-table-2 | Database.insert | nyxus | 1024 | reference | 1,162,186 | 1,162,377 | +191 |
| insert-table-3 | Database.insert | hylix | 32 | reference | 884,511 | 1,052,843 | +168,332 |
| insert-table-3 | Database.insert | minima | 32 | reference | 1,005,819 | 1,006,615 | +796 |
| insert-table-3 | Database.insert | nyxus | 32 | flat | 838,790 | 847,733 | +8,943 |
| insert-table-4 | Database.insert | hylix | 32 | reference | 859,117 | 1,021,683 | +162,566 |
| insert-table-4 | Database.insert | minima | 32 | reference | 988,367 | 988,021 | -346 |
| insert-table-4 | Database.insert | nyxus | 32 | flat | 829,221 | 829,310 | +89 |
| insert-unique | Database.insert | hylix | 32 | reference | 840,948 | 688,037 | -152,911 |
| insert-unique | Database.insert | minima | 32 | reference | 506,696 | 510,237 | +3,541 |
| insert-unique | Database.insert | nyxus | 32 | reference | 506,784 | 510,024 | +3,240 |
| key-codec | Key.encode, Key.decode | hylix | 32 | reference | 343,597 | 343,544 | -53 |
| key-codec | Key.encode, Key.decode | minima | 32 | reference | 262,916 | 262,851 | -65 |
| key-codec | Key.encode, Key.decode | nyxus | 32 | reference | 262,912 | 262,859 | -53 |
| length-nonempty | TableRead.len | hylix | 32 | reference | 588,822 | 589,229 | +407 |
| length-nonempty | TableRead.len | hylix | 1024 | reference | 588,720 | 589,127 | +407 |
| length-nonempty | TableRead.len | minima | 32 | reference | 422,538 | 422,958 | +420 |
| length-nonempty | TableRead.len | minima | 1024 | reference | 422,738 | 423,158 | +420 |
| length-nonempty | TableRead.len | nyxus | 32 | reference | 422,545 | 422,950 | +405 |
| length-nonempty | TableRead.len | nyxus | 1024 | reference | 422,745 | 423,150 | +405 |
| length-zero | TableRead.len | hylix | 32 | reference | 932,955 | 933,362 | +407 |
| length-zero | TableRead.len | minima | 32 | reference | 422,538 | 422,958 | +420 |
| length-zero | TableRead.len | nyxus | 32 | reference | 422,545 | 422,950 | +405 |
| lookup-error | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 599,130 | 599,964 | +834 |
| lookup-error | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 588,834 | 589,812 | +978 |
| lookup-error | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 505,826 | 506,675 | +849 |
| lookup-filter | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 611,932 | 613,112 | +1,180 |
| lookup-filter | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 598,994 | 600,409 | +1,415 |
| lookup-filter | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 511,555 | 512,750 | +1,195 |
| lookup-hint-exhausted | TableRead.lookup, Iterator.size_hint | hylix | 32 | reference | 935,585 | 936,308 | +723 |
| lookup-hint-exhausted | TableRead.lookup, Iterator.size_hint | minima | 32 | reference | 505,011 | 505,694 | +683 |
| lookup-hint-exhausted | TableRead.lookup, Iterator.size_hint | nyxus | 32 | reference | 506,075 | 506,740 | +665 |
| lookup-hint-filter | TableRead.lookup, Iterator.size_hint | hylix | 32 | reference | 597,650 | 598,301 | +651 |
| lookup-hint-filter | TableRead.lookup, Iterator.size_hint | minima | 32 | reference | 588,821 | 589,519 | +698 |
| lookup-hint-filter | TableRead.lookup, Iterator.size_hint | nyxus | 32 | reference | 507,151 | 507,799 | +648 |
| lookup-hint-initial | TableRead.lookup, Iterator.size_hint | hylix | 32 | reference | 590,432 | 590,911 | +479 |
| lookup-hint-initial | TableRead.lookup, Iterator.size_hint | minima | 32 | reference | 504,146 | 504,638 | +492 |
| lookup-hint-initial | TableRead.lookup, Iterator.size_hint | nyxus | 32 | reference | 505,295 | 505,772 | +477 |
| lookup-hint-partial | TableRead.lookup, Iterator.size_hint | hylix | 32 | reference | 597,273 | 597,891 | +618 |
| lookup-hint-partial | TableRead.lookup, Iterator.size_hint | minima | 32 | reference | 588,407 | 589,101 | +694 |
| lookup-hint-partial | TableRead.lookup, Iterator.size_hint | nyxus | 32 | reference | 506,771 | 507,393 | +622 |
| lookup-ordered | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 606,487 | 607,491 | +1,004 |
| lookup-ordered | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 594,384 | 595,590 | +1,206 |
| lookup-ordered | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 509,770 | 510,775 | +1,005 |
| lookup-prefix | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 598,387 | 599,093 | +706 |
| lookup-prefix | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 590,340 | 591,120 | +780 |
| lookup-prefix | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 508,471 | 509,168 | +697 |
| lookup-take | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 598,378 | 599,035 | +657 |
| lookup-take | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 590,331 | 591,062 | +731 |
| lookup-take | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 508,462 | 509,123 | +661 |
| lookup-zero | TableRead.lookup, Iterator.next, Iterator.fused | hylix | 32 | reference | 590,030 | 590,506 | +476 |
| lookup-zero | TableRead.lookup, Iterator.next, Iterator.fused | minima | 32 | reference | 503,744 | 504,231 | +487 |
| lookup-zero | TableRead.lookup, Iterator.next, Iterator.fused | nyxus | 32 | reference | 504,893 | 505,367 | +474 |
| migration-12 | migration.migrate, migration.Owned, migration.New | hylix | 32 | flat | 19,776,398 | 43,460,020 | +23,683,622 |
| migration-12 | migration.migrate, migration.Owned, migration.New | nyxus | 32 | flat | 35,097,946 | 125,279,741 | +90,181,795 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | hylix | 32 | flat | 20,822,135 | 42,906,345 | +22,084,210 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | hylix | 1024 | flat | 91,428,302 | 114,566,383 | +23,138,081 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | minima | 32 | flat | 41,071,887 | 166,678,982 | +125,607,095 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | minima | 1024 | flat | 76,652,105 | 201,873,979 | +125,221,874 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | nyxus | 32 | flat | 35,495,972 | 125,404,103 | +89,908,131 |
| migration-20 | migration.migrate, migration.Reindex, migration.New | nyxus | 1024 | flat | 69,356,241 | 159,555,159 | +90,198,918 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | hylix | 32 | flat | 19,553,146 | 44,056,888 | +24,503,742 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | hylix | 1024 | flat | 28,271,098 | 142,924,671 | +114,653,573 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | minima | 32 | flat | 40,848,542 | 166,738,150 | +125,889,608 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | minima | 1024 | flat | 45,886,151 | 192,403,594 | +146,517,443 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | nyxus | 32 | flat | 35,103,175 | 125,270,428 | +90,167,253 |
| migration-21 | migration.migrate, migration.Recode, migration.New, migration.Sink.store | nyxus | 1024 | flat | 38,503,513 | 148,879,578 | +110,376,065 |
| migration-22 | migration.migrate, migration.Consume, migration.New | hylix | 32 | flat | 19,553,146 | 43,234,384 | +23,681,238 |
| migration-22 | migration.migrate, migration.Consume, migration.New | hylix | 1024 | flat | 28,271,098 | 121,697,602 | +93,426,504 |
| migration-22 | migration.migrate, migration.Consume, migration.New | minima | 32 | flat | 40,848,670 | 166,738,368 | +125,889,698 |
| migration-22 | migration.migrate, migration.Consume, migration.New | minima | 1024 | flat | 45,890,247 | 192,411,748 | +146,521,501 |
| migration-22 | migration.migrate, migration.Consume, migration.New | nyxus | 32 | flat | 35,103,303 | 125,284,121 | +90,180,818 |
| migration-22 | migration.migrate, migration.Consume, migration.New | nyxus | 1024 | flat | 38,507,609 | 147,903,960 | +109,396,351 |
| migration-23 | migration.migrate, migration.Drop, migration.New | hylix | 32 | flat | 19,398,677 | 41,539,149 | +22,140,472 |
| migration-23 | migration.migrate, migration.Drop, migration.New | minima | 32 | flat | 40,508,477 | 166,118,315 | +125,609,838 |
| migration-23 | migration.migrate, migration.Drop, migration.New | nyxus | 32 | flat | 35,060,499 | 124,965,867 | +89,905,368 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | hylix | 32 | flat | 21,052,568 | 44,365,151 | +23,312,583 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | hylix | 1024 | flat | 96,002,255 | 160,995,258 | +64,993,003 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | minima | 32 | flat | 41,100,030 | 167,132,631 | +126,032,601 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | minima | 1024 | flat | 77,837,052 | 212,166,350 | +134,329,298 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | nyxus | 32 | flat | 35,505,301 | 125,494,375 | +89,989,074 |
| migration-24 | migration.migrate, migration.Foreign, migration.New | nyxus | 1024 | flat | 70,399,726 | 165,402,009 | +95,002,283 |
| migration-26 | migration.migrate, migration.Seed, migration.New, migration.TableSink.store | hylix | 32 | flat | 20,000,513 | 42,151,809 | +22,151,296 |
| migration-26 | migration.migrate, migration.Seed, migration.New, migration.TableSink.store | minima | 32 | flat | 40,941,912 | 166,576,711 | +125,634,799 |
| migration-26 | migration.migrate, migration.Seed, migration.New, migration.TableSink.store | nyxus | 32 | flat | 35,300,040 | 125,216,852 | +89,916,812 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | hylix | 32 | flat | 18,318,981 | 35,122,106 | +16,803,125 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | hylix | 1024 | flat | 106,775,445 | 143,345,367 | +36,569,922 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | minima | 32 | flat | 29,054,950 | 122,950,258 | +93,895,308 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | minima | 1024 | flat | 72,744,007 | 165,324,304 | +92,580,297 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | nyxus | 32 | flat | 25,221,727 | 93,127,617 | +67,905,890 |
| migration-bad-final-parent | migration.migrate, migration.rollback, migration.New | nyxus | 1024 | flat | 63,515,578 | 132,210,066 | +68,694,488 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | hylix | 32 | flat | 17,541,240 | 38,266,872 | +20,725,632 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | hylix | 1024 | flat | 26,259,192 | 137,134,655 | +110,875,463 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | minima | 32 | flat | 34,621,764 | 144,367,994 | +109,746,230 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | minima | 1024 | flat | 39,659,373 | 170,033,438 | +130,374,065 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | nyxus | 32 | flat | 29,763,042 | 108,511,077 | +78,748,035 |
| migration-late-trap | migration.migrate, migration.rollback, migration.New, migration.Sink.store | nyxus | 1024 | flat | 33,163,380 | 132,120,227 | +98,956,847 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | hylix | 32 | flat | 16,296,519 | 30,222,815 | +13,926,296 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | hylix | 1024 | flat | 16,443,563 | 30,361,284 | +13,917,721 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | minima | 32 | flat | 28,074,475 | 99,735,098 | +71,660,623 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | minima | 1024 | flat | 29,209,001 | 100,870,346 | +71,661,345 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | nyxus | 32 | flat | 24,711,120 | 74,972,068 | +50,260,948 |
| migration-mapper-refusal | migration.migrate, migration.rollback, migration.New, migration.Sink.store | nyxus | 1024 | flat | 26,306,924 | 76,452,150 | +50,145,226 |
| minima-resource-construction | Resources.minima | minima | 32 | reference | 507,497 | 507,497 | +0 |
| minima-root | Database.minima_root | minima | 32 | reference | 582,606 | 1,545,182 | +962,576 |
| owning-body | Database.with_row, Ownership.payload | hylix | 32 | reference | 593,969 | 594,089 | +120 |
| owning-body | Database.with_row, Ownership.payload | nyxus | 32 | reference | 424,044 | 424,195 | +151 |
| owning-contains | Database.contains_key, Ownership.payload | hylix | 32 | reference | 588,941 | 589,102 | +161 |
| owning-contains | Database.contains_key, Ownership.payload | nyxus | 32 | reference | 422,599 | 422,745 | +146 |
| owning-projected | Database.with_row, Ownership.payload | hylix | 32 | reference | 591,113 | 591,238 | +125 |
| owning-projected | Database.with_row, Ownership.payload | nyxus | 32 | reference | 423,377 | 423,527 | +150 |
| owning-replace | Database.replace, Ownership.retire | hylix | 32 | reference | 864,527 | 1,029,535 | +165,008 |
| owning-replace | Database.replace, Ownership.retire | nyxus | 32 | flat | 833,692 | 834,017 | +325 |
| plan-accessors-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 364,867 | 364,619 | -248 |
| plan-accessors-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 363,229 | 362,975 | -254 |
| plan-accessors-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 364,182 | 363,934 | -248 |
| plan-accessors-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 343,259 | 343,102 | -157 |
| plan-accessors-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 262,574 | 262,411 | -163 |
| plan-accessors-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 262,574 | 262,417 | -157 |
| plan-accessors-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 369,076 | 368,759 | -317 |
| plan-accessors-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 367,205 | 366,882 | -323 |
| plan-accessors-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 368,391 | 368,074 | -317 |
| plan-accessors-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 363,341 | 363,208 | -133 |
| plan-accessors-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 361,703 | 361,564 | -139 |
| plan-accessors-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 362,656 | 362,523 | -133 |
| planner-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 364,867 | 364,619 | -248 |
| planner-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 363,229 | 362,975 | -254 |
| planner-cascade | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 364,182 | 363,934 | -248 |
| planner-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 343,259 | 343,102 | -157 |
| planner-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 262,574 | 262,411 | -163 |
| planner-empty | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 262,574 | 262,417 | -157 |
| planner-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 369,076 | 368,759 | -317 |
| planner-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 367,205 | 366,882 | -323 |
| planner-null | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 368,391 | 368,074 | -317 |
| planner-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | hylix | 32 | reference | 363,341 | 363,208 | -133 |
| planner-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | minima | 32 | reference | 361,703 | 361,564 | -139 |
| planner-restrict | planner.plan, Plan.rows, Plan.nullifies, Plan.len, Plan.is_empty, Plan.logical_bytes | nyxus | 32 | reference | 362,656 | 362,523 | -133 |
| query-view | TableRead.query | hylix | 32 | reference | 588,776 | 588,636 | -140 |
| query-view | TableRead.query | minima | 32 | reference | 422,492 | 422,328 | -164 |
| query-view | TableRead.query | nyxus | 32 | reference | 422,499 | 422,336 | -163 |
| read-empty-hit | Database.read | hylix | 32 | reference | 588,769 | 589,176 | +407 |
| read-empty-hit | Database.read | hylix | 1024 | reference | 588,467 | 588,874 | +407 |
| read-empty-hit | Database.read | minima | 32 | reference | 422,485 | 422,905 | +420 |
| read-empty-hit | Database.read | minima | 1024 | reference | 422,485 | 422,905 | +420 |
| read-empty-hit | Database.read | nyxus | 32 | reference | 422,492 | 422,897 | +405 |
| read-empty-hit | Database.read | nyxus | 1024 | reference | 422,492 | 422,897 | +405 |
| relationship-cascade | Database.remove_with_effects, Foreign.cascade | hylix | 32 | reference | 981,050 | 988,608 | +7,558 |
| relationship-cascade | Database.remove_with_effects, Foreign.cascade | minima | 32 | reference | 839,280 | 845,348 | +6,068 |
| relationship-cascade | Database.remove_with_effects, Foreign.cascade | nyxus | 32 | reference | 512,397 | 520,169 | +7,772 |
| relationship-cascade-bound-bytes | Database.remove_with_effects | hylix | 32 | reference | 587,731 | 587,964 | +233 |
| relationship-cascade-bound-bytes | Database.remove_with_effects | minima | 32 | reference | 502,789 | 503,064 | +275 |
| relationship-cascade-bound-bytes | Database.remove_with_effects | nyxus | 32 | reference | 422,271 | 422,519 | +248 |
| relationship-cascade-bound-edges | Database.remove_with_effects | hylix | 32 | reference | 679,300 | 679,771 | +471 |
| relationship-cascade-bound-edges | Database.remove_with_effects | minima | 32 | reference | 508,645 | 509,238 | +593 |
| relationship-cascade-bound-edges | Database.remove_with_effects | nyxus | 32 | reference | 507,388 | 507,926 | +538 |
| relationship-cascade-bound-rows | Database.remove_with_effects | hylix | 32 | reference | 679,385 | 679,808 | +423 |
| relationship-cascade-bound-rows | Database.remove_with_effects | minima | 32 | reference | 508,299 | 508,844 | +545 |
| relationship-cascade-bound-rows | Database.remove_with_effects | nyxus | 32 | reference | 507,042 | 507,532 | +490 |
| relationship-cycle-diamond | Database.remove_with_effects, Cascade.dedup | hylix | 32 | reference | 994,542 | 1,003,070 | +8,528 |
| relationship-cycle-diamond | Database.remove_with_effects, Cascade.dedup | minima | 32 | reference | 687,349 | 694,507 | +7,158 |
| relationship-cycle-diamond | Database.remove_with_effects, Cascade.dedup | nyxus | 32 | reference | 516,999 | 525,980 | +8,981 |
| relationship-null | Database.remove_with_effects, Foreign.null | hylix | 32 | reference | 996,242 | 1,008,963 | +12,721 |
| relationship-null | Database.remove_with_effects, Foreign.null | minima | 32 | reference | 851,669 | 864,639 | +12,970 |
| relationship-null | Database.remove_with_effects, Foreign.null | nyxus | 32 | reference | 526,816 | 538,295 | +11,479 |
| relationship-null-alias | Database.remove | hylix | 32 | reference | 996,242 | 1,009,103 | +12,861 |
| relationship-null-alias | Database.remove | minima | 32 | reference | 851,669 | 864,779 | +13,110 |
| relationship-null-alias | Database.remove | nyxus | 32 | reference | 526,816 | 538,435 | +11,619 |
| relationship-null-conflict | Database.remove_with_effects, Foreign.null-conflict | hylix | 32 | reference | 709,088 | 712,286 | +3,198 |
| relationship-null-conflict | Database.remove_with_effects, Foreign.null-conflict | minima | 32 | reference | 600,785 | 605,380 | +4,595 |
| relationship-null-conflict | Database.remove_with_effects, Foreign.null-conflict | nyxus | 32 | reference | 519,679 | 522,798 | +3,119 |
| relationship-null-grouped | Database.remove_many, SetNull.grouped | hylix | 32 | reference | 1,033,942 | 1,049,306 | +15,364 |
| relationship-null-grouped | Database.remove_many, SetNull.grouped | minima | 32 | reference | 862,045 | 876,750 | +14,705 |
| relationship-null-grouped | Database.remove_many, SetNull.grouped | nyxus | 32 | reference | 533,589 | 547,970 | +14,381 |
| relationship-restrict | Database.remove_with_effects, Foreign.restrict | hylix | 32 | flat | 695,173 | 774,999 | +79,826 |
| relationship-restrict | Database.remove_with_effects, Foreign.restrict | minima | 32 | reference | 508,720 | 509,436 | +716 |
| relationship-restrict | Database.remove_with_effects, Foreign.restrict | nyxus | 32 | reference | 507,463 | 508,124 | +661 |
| remove-effects-existing | Database.remove_with_effects | hylix | 32 | reference | 983,351 | 983,627 | +276 |
| remove-effects-existing | Database.remove_with_effects | hylix | 1024 | flat | 2,003,836 | 2,065,101 | +61,265 |
| remove-effects-existing | Database.remove_with_effects | minima | 32 | flat | 670,454 | 670,868 | +414 |
| remove-effects-existing | Database.remove_with_effects | minima | 1024 | flat | 1,233,749 | 1,234,171 | +422 |
| remove-effects-existing | Database.remove_with_effects | nyxus | 32 | reference | 428,266 | 428,536 | +270 |
| remove-effects-existing | Database.remove_with_effects | nyxus | 1024 | reference | 1,071,561 | 1,071,831 | +270 |
| remove-effects-missing | Database.remove_with_effects | hylix | 32 | reference | 590,299 | 590,520 | +221 |
| remove-effects-missing | Database.remove_with_effects | minima | 32 | reference | 422,735 | 422,991 | +256 |
| remove-effects-missing | Database.remove_with_effects | nyxus | 32 | reference | 422,711 | 422,944 | +233 |
| remove-effects-missing-tiny-byte-budget | Database.remove_with_effects | hylix | 32 | reference | 590,125 | 590,316 | +191 |
| remove-effects-missing-tiny-byte-budget | Database.remove_with_effects | minima | 32 | reference | 422,659 | 422,863 | +204 |
| remove-effects-missing-tiny-byte-budget | Database.remove_with_effects | nyxus | 32 | reference | 422,570 | 422,757 | +187 |
| remove-effects-present-tiny-byte-budget | Database.remove_with_effects | hylix | 32 | reference | 590,039 | 590,230 | +191 |
| remove-effects-present-tiny-byte-budget | Database.remove_with_effects | minima | 32 | reference | 502,591 | 502,819 | +228 |
| remove-effects-present-tiny-byte-budget | Database.remove_with_effects | nyxus | 32 | reference | 422,030 | 422,254 | +224 |
| remove-existing | Database.remove | hylix | 32 | reference | 983,351 | 983,767 | +416 |
| remove-existing | Database.remove | hylix | 1024 | flat | 2,003,836 | 2,065,241 | +61,405 |
| remove-existing | Database.remove | minima | 32 | flat | 670,454 | 671,008 | +554 |
| remove-existing | Database.remove | minima | 1024 | flat | 1,233,749 | 1,234,311 | +562 |
| remove-existing | Database.remove | nyxus | 32 | reference | 428,266 | 428,676 | +410 |
| remove-existing | Database.remove | nyxus | 1024 | reference | 1,071,561 | 1,071,971 | +410 |
| remove-many-duplicates | Database.remove_many | hylix | 32 | reference | 1,149,142 | 1,156,041 | +6,899 |
| remove-many-duplicates | Database.remove_many | minima | 32 | flat | 1,011,847 | 1,017,969 | +6,122 |
| remove-many-duplicates | Database.remove_many | nyxus | 32 | flat | 846,984 | 855,008 | +8,024 |
| remove-many-missing | Database.remove_many | hylix | 32 | reference | 676,030 | 676,286 | +256 |
| remove-many-missing | Database.remove_many | minima | 32 | reference | 508,984 | 509,195 | +211 |
| remove-many-missing | Database.remove_many | nyxus | 32 | reference | 508,836 | 509,064 | +228 |
| remove-many-two | Database.remove_many | hylix | 32 | reference | 1,148,846 | 1,155,739 | +6,893 |
| remove-many-two | Database.remove_many | minima | 32 | flat | 1,011,551 | 1,017,671 | +6,120 |
| remove-many-two | Database.remove_many | nyxus | 32 | flat | 846,688 | 854,706 | +8,018 |
| remove-missing | Database.remove | hylix | 32 | reference | 590,299 | 590,538 | +239 |
| remove-missing | Database.remove | minima | 32 | reference | 422,735 | 423,009 | +274 |
| remove-missing | Database.remove | nyxus | 32 | reference | 422,711 | 422,962 | +251 |
| remove-missing-tiny-byte-budget | Database.remove | hylix | 32 | reference | 590,125 | 590,334 | +209 |
| remove-missing-tiny-byte-budget | Database.remove | minima | 32 | reference | 422,659 | 422,881 | +222 |
| remove-missing-tiny-byte-budget | Database.remove | nyxus | 32 | reference | 422,570 | 422,775 | +205 |
| remove-present-tiny-byte-budget | Database.remove | hylix | 32 | reference | 590,039 | 590,248 | +209 |
| remove-present-tiny-byte-budget | Database.remove | minima | 32 | reference | 502,591 | 502,837 | +246 |
| remove-present-tiny-byte-budget | Database.remove | nyxus | 32 | reference | 422,030 | 422,272 | +242 |
| replace-all-indexes | Database.replace | hylix | 32 | reference | 940,381 | 1,102,988 | +162,607 |
| replace-all-indexes | Database.replace | minima | 32 | reference | 674,647 | 674,468 | -179 |
| replace-all-indexes | Database.replace | nyxus | 32 | reference | 512,108 | 512,371 | +263 |
| replace-batch-0 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 342,695 | 422,827 | +80,132 |
| replace-batch-0 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 261,984 | 261,832 | -152 |
| replace-batch-0 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 261,992 | 261,840 | -152 |
| replace-batch-1 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 947,875 | 1,110,502 | +162,627 |
| replace-batch-1 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,008,529 | 1,008,372 | -157 |
| replace-batch-1 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 845,926 | 846,421 | +495 |
| replace-batch-100 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | flat | 13,527,134 | 14,381,354 | +854,220 |
| replace-batch-100 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 3,234,147 | 3,202,607 | -31,540 |
| replace-batch-100 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | flat | 2,791,992 | 2,834,838 | +42,846 |
| replace-batch-16 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 2,767,154 | 2,968,331 | +201,177 |
| replace-batch-16 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,344,800 | 1,339,888 | -4,912 |
| replace-batch-16 | Database.replace_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | flat | 1,139,990 | 1,147,064 | +7,074 |
| replace-batch-failure-0 | Database.replace_many | hylix | 32 | reference | 909,057 | 747,795 | -161,262 |
| replace-batch-failure-0 | Database.replace_many | minima | 32 | reference | 579,594 | 579,731 | +137 |
| replace-batch-failure-0 | Database.replace_many | nyxus | 32 | reference | 579,795 | 579,894 | +99 |
| replace-batch-failure-15 | Database.replace_many | hylix | 32 | reference | 2,641,857 | 2,841,354 | +199,497 |
| replace-batch-failure-15 | Database.replace_many | minima | 32 | reference | 1,328,293 | 1,323,713 | -4,580 |
| replace-batch-failure-15 | Database.replace_many | nyxus | 32 | flat | 1,126,265 | 1,132,943 | +6,678 |
| replace-batch-failure-7 | Database.replace_many | hylix | 32 | reference | 1,747,458 | 1,926,320 | +178,862 |
| replace-batch-failure-7 | Database.replace_many | minima | 32 | reference | 1,182,418 | 1,180,374 | -2,044 |
| replace-batch-failure-7 | Database.replace_many | nyxus | 32 | flat | 1,002,926 | 1,006,220 | +3,294 |
| replace-batch-suffix | Database.replace_many | hylix | 32 | reference | 1,744,314 | 1,922,361 | +178,047 |
| replace-batch-suffix | Database.replace_many | minima | 32 | reference | 1,181,087 | 1,179,028 | -2,059 |
| replace-batch-suffix | Database.replace_many | nyxus | 32 | flat | 1,001,630 | 1,004,897 | +3,267 |
| replace-invalid | Database.replace | hylix | 32 | reference | 835,355 | 674,141 | -161,214 |
| replace-invalid | Database.replace | minima | 32 | reference | 505,912 | 505,748 | -164 |
| replace-invalid | Database.replace | nyxus | 32 | reference | 504,712 | 504,649 | -63 |
| replace-missing | Database.replace | hylix | 32 | reference | 834,401 | 673,105 | -161,296 |
| replace-missing | Database.replace | minima | 32 | reference | 504,901 | 504,949 | +48 |
| replace-missing | Database.replace | nyxus | 32 | reference | 505,142 | 505,134 | -8 |
| replace-same | Database.replace | hylix | 32 | reference | 840,685 | 1,003,153 | +162,468 |
| replace-same | Database.replace | minima | 32 | reference | 667,790 | 667,461 | -329 |
| replace-same | Database.replace | nyxus | 32 | reference | 505,225 | 505,364 | +139 |
| replace-score-only | Database.replace | hylix | 32 | reference | 869,980 | 1,032,487 | +162,507 |
| replace-score-only | Database.replace | hylix | 1024 | reference | 1,838,465 | 2,000,972 | +162,507 |
| replace-score-only | Database.replace | minima | 32 | reference | 669,260 | 668,966 | -294 |
| replace-score-only | Database.replace | minima | 1024 | reference | 1,149,812 | 1,149,518 | -294 |
| replace-score-only | Database.replace | nyxus | 32 | reference | 506,695 | 506,869 | +174 |
| replace-score-only | Database.replace | nyxus | 1024 | reference | 987,247 | 987,427 | +180 |
| replace-sparse-absence | Database.replace | hylix | 32 | reference | 843,744 | 1,005,786 | +162,042 |
| replace-sparse-absence | Database.replace | minima | 32 | reference | 667,992 | 667,452 | -540 |
| replace-sparse-absence | Database.replace | nyxus | 32 | reference | 505,418 | 505,390 | -28 |
| replace-sparse-presence | Database.replace | hylix | 32 | reference | 848,569 | 1,010,586 | +162,017 |
| replace-sparse-presence | Database.replace | minima | 32 | reference | 668,190 | 667,631 | -559 |
| replace-sparse-presence | Database.replace | nyxus | 32 | reference | 505,603 | 505,559 | -44 |
| replace-unique-refusal | Database.replace | hylix | 32 | reference | 840,839 | 688,281 | -152,558 |
| replace-unique-refusal | Database.replace | minima | 32 | reference | 508,175 | 511,537 | +3,362 |
| replace-unique-refusal | Database.replace | nyxus | 32 | reference | 506,971 | 510,195 | +3,224 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 685,418 | 673,742 | -11,676 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | hylix | 1024 | flat | 4,402,289 | 4,095,585 | -306,704 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 650,892 | 639,998 | -10,894 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | minima | 1024 | reference | 3,123,725 | 2,772,575 | -351,150 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 430,920 | 433,406 | +2,486 |
| rows-all | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 1024 | reference | 1,129,555 | 1,203,465 | +73,910 |
| rows-bounded | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 623,763 | 620,489 | -3,274 |
| rows-bounded | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 600,556 | 598,233 | -2,323 |
| rows-bounded | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 427,309 | 427,991 | +682 |
| rows-empty | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 935,013 | 934,029 | -984 |
| rows-empty | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 423,183 | 423,278 | +95 |
| rows-empty | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 423,031 | 423,214 | +183 |
| rows-filter | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 626,062 | 621,919 | -4,143 |
| rows-filter | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 606,352 | 603,261 | -3,091 |
| rows-filter | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 427,588 | 428,680 | +1,092 |
| rows-hint-exhausted | TableRead.rows, Iterator.size_hint | hylix | 32 | reference | 936,454 | 935,494 | -960 |
| rows-hint-exhausted | TableRead.rows, Iterator.size_hint | minima | 32 | reference | 504,632 | 504,741 | +109 |
| rows-hint-exhausted | TableRead.rows, Iterator.size_hint | nyxus | 32 | reference | 505,622 | 505,819 | +197 |
| rows-hint-filter | TableRead.rows, Iterator.size_hint | hylix | 32 | reference | 606,164 | 604,514 | -1,650 |
| rows-hint-filter | TableRead.rows, Iterator.size_hint | minima | 32 | reference | 590,187 | 589,667 | -520 |
| rows-hint-filter | TableRead.rows, Iterator.size_hint | nyxus | 32 | reference | 507,517 | 507,876 | +359 |
| rows-hint-initial | TableRead.rows, Iterator.size_hint | hylix | 32 | reference | 591,741 | 598,771 | +7,030 |
| rows-hint-initial | TableRead.rows, Iterator.size_hint | minima | 32 | reference | 504,266 | 504,907 | +641 |
| rows-hint-initial | TableRead.rows, Iterator.size_hint | nyxus | 32 | reference | 505,415 | 506,028 | +613 |
| rows-hint-partial | TableRead.rows, Iterator.size_hint | hylix | 32 | reference | 605,786 | 604,098 | -1,688 |
| rows-hint-partial | TableRead.rows, Iterator.size_hint | minima | 32 | reference | 589,803 | 589,249 | -554 |
| rows-hint-partial | TableRead.rows, Iterator.size_hint | nyxus | 32 | reference | 507,135 | 507,462 | +327 |
| rows-mapper-first | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 600,367 | 599,139 | -1,228 |
| rows-mapper-first | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 504,840 | 504,733 | -107 |
| rows-mapper-first | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 422,904 | 423,266 | +362 |
| rows-mapper-third | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 605,671 | 603,765 | -1,906 |
| rows-mapper-third | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 588,996 | 588,203 | -793 |
| rows-mapper-third | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 423,322 | 423,828 | +506 |
| rows-prefix | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 606,720 | 604,725 | -1,995 |
| rows-prefix | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 590,029 | 589,169 | -860 |
| rows-prefix | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 424,358 | 424,786 | +428 |
| rows-zero | TableRead.rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 589,526 | 589,325 | -201 |
| rows-zero | TableRead.rows, Iterator.next, Iterator.fused | minima | 32 | reference | 422,614 | 423,023 | +409 |
| rows-zero | TableRead.rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 422,621 | 423,007 | +386 |
| scan-keys-after | TableRead.scan_keys | hylix | 32 | reference | 614,722 | 616,871 | +2,149 |
| scan-keys-after | TableRead.scan_keys | minima | 32 | reference | 425,463 | 507,887 | +82,424 |
| scan-keys-after | TableRead.scan_keys | nyxus | 32 | reference | 425,470 | 508,029 | +82,559 |
| scan-keys-all | TableRead.scan_keys | hylix | 32 | reference | 620,573 | 623,509 | +2,936 |
| scan-keys-all | TableRead.scan_keys | hylix | 1024 | reference | 707,267 | 710,123 | +2,856 |
| scan-keys-all | TableRead.scan_keys | minima | 32 | reference | 424,590 | 507,052 | +82,462 |
| scan-keys-all | TableRead.scan_keys | minima | 1024 | reference | 584,660 | 667,122 | +82,462 |
| scan-keys-all | TableRead.scan_keys | nyxus | 32 | reference | 424,597 | 507,078 | +82,481 |
| scan-keys-all | TableRead.scan_keys | nyxus | 1024 | reference | 664,667 | 747,148 | +82,481 |
| scan-keys-bad-kind | TableRead.scan_keys | hylix | 32 | reference | 588,525 | 591,528 | +3,003 |
| scan-keys-bad-kind | TableRead.scan_keys | minima | 32 | reference | 422,243 | 505,252 | +83,009 |
| scan-keys-bad-kind | TableRead.scan_keys | nyxus | 32 | reference | 422,248 | 505,249 | +83,001 |
| scan-keys-bounded | TableRead.scan_keys | hylix | 32 | reference | 617,755 | 621,857 | +4,102 |
| scan-keys-bounded | TableRead.scan_keys | minima | 32 | reference | 424,709 | 508,030 | +83,321 |
| scan-keys-bounded | TableRead.scan_keys | nyxus | 32 | reference | 424,716 | 507,934 | +83,218 |
| scan-keys-empty | TableRead.scan_keys | hylix | 32 | reference | 933,166 | 936,451 | +3,285 |
| scan-keys-empty | TableRead.scan_keys | minima | 32 | reference | 422,671 | 505,682 | +83,011 |
| scan-keys-empty | TableRead.scan_keys | nyxus | 32 | reference | 422,678 | 505,674 | +82,996 |
| scan-keys-reversed | TableRead.scan_keys | hylix | 32 | reference | 588,847 | 591,888 | +3,041 |
| scan-keys-reversed | TableRead.scan_keys | minima | 32 | reference | 422,571 | 505,620 | +83,049 |
| scan-keys-reversed | TableRead.scan_keys | nyxus | 32 | reference | 422,578 | 505,612 | +83,034 |
| scan-keys-zero | TableRead.scan_keys | hylix | 32 | reference | 588,826 | 589,319 | +493 |
| scan-keys-zero | TableRead.scan_keys | minima | 32 | reference | 422,542 | 423,049 | +507 |
| scan-keys-zero | TableRead.scan_keys | nyxus | 32 | reference | 422,549 | 423,041 | +492 |
| table-contains-hit | TableRead.contains_key | hylix | 32 | reference | 590,601 | 591,037 | +436 |
| table-contains-hit | TableRead.contains_key | hylix | 1024 | reference | 674,024 | 674,462 | +438 |
| table-contains-hit | TableRead.contains_key | minima | 32 | reference | 503,187 | 503,633 | +446 |
| table-contains-hit | TableRead.contains_key | minima | 1024 | reference | 583,303 | 583,749 | +446 |
| table-contains-hit | TableRead.contains_key | nyxus | 32 | reference | 422,658 | 423,069 | +411 |
| table-contains-hit | TableRead.contains_key | nyxus | 1024 | reference | 502,776 | 503,187 | +411 |
| table-contains-miss | TableRead.contains_key | hylix | 32 | reference | 590,687 | 591,123 | +436 |
| table-contains-miss | TableRead.contains_key | minima | 32 | reference | 423,255 | 423,677 | +422 |
| table-contains-miss | TableRead.contains_key | nyxus | 32 | reference | 423,161 | 423,572 | +411 |
| table-with-row-hit | TableRead.with_row | hylix | 32 | reference | 592,401 | 592,814 | +413 |
| table-with-row-hit | TableRead.with_row | hylix | 1024 | reference | 675,840 | 676,253 | +413 |
| table-with-row-hit | TableRead.with_row | minima | 32 | reference | 504,762 | 505,219 | +457 |
| table-with-row-hit | TableRead.with_row | minima | 1024 | reference | 584,878 | 585,335 | +457 |
| table-with-row-hit | TableRead.with_row | nyxus | 32 | reference | 423,404 | 423,828 | +424 |
| table-with-row-hit | TableRead.with_row | nyxus | 1024 | reference | 503,526 | 503,950 | +424 |
| table-with-row-miss | TableRead.with_row | hylix | 32 | reference | 591,537 | 591,962 | +425 |
| table-with-row-miss | TableRead.with_row | minima | 32 | reference | 423,967 | 424,406 | +439 |
| table-with-row-miss | TableRead.with_row | nyxus | 32 | reference | 423,990 | 424,414 | +424 |
| text-empty | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | hylix | 32 | reference | 342,545 | 342,494 | -51 |
| text-empty | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | minima | 32 | reference | 261,864 | 261,801 | -63 |
| text-empty | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | nyxus | 32 | reference | 261,860 | 261,809 | -51 |
| text-overlength | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | hylix | 32 | reference | 344,487 | 344,525 | +38 |
| text-overlength | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | minima | 32 | reference | 342,666 | 342,687 | +21 |
| text-overlength | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | nyxus | 32 | reference | 343,802 | 343,840 | +38 |
| text-utf8-full | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | hylix | 32 | reference | 426,302 | 426,251 | -51 |
| text-utf8-full | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | minima | 32 | reference | 425,388 | 425,325 | -63 |
| text-utf8-full | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | nyxus | 32 | reference | 425,617 | 425,566 | -51 |
| text-valid | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | hylix | 32 | reference | 345,596 | 345,545 | -51 |
| text-valid | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | minima | 32 | reference | 344,682 | 344,619 | -63 |
| text-valid | Text.new, Text.as_str, Text.as_bytes, Text.len, Text.is_empty | nyxus | 32 | reference | 344,911 | 344,860 | -51 |
| update-all-indexes | Database.update_with | hylix | 32 | reference | 940,359 | 1,102,673 | +162,314 |
| update-all-indexes | Database.update_with | minima | 32 | reference | 674,625 | 674,499 | -126 |
| update-all-indexes | Database.update_with | nyxus | 32 | reference | 512,054 | 512,368 | +314 |
| update-factory-refusal | Database.update_with | hylix | 32 | reference | 835,057 | 673,173 | -161,884 |
| update-factory-refusal | Database.update_with | minima | 32 | reference | 505,636 | 505,511 | -125 |
| update-factory-refusal | Database.update_with | nyxus | 32 | reference | 504,404 | 504,410 | +6 |
| update-invalid | Database.update_with | hylix | 32 | reference | 835,333 | 673,842 | -161,491 |
| update-invalid | Database.update_with | minima | 32 | reference | 505,890 | 505,721 | -169 |
| update-invalid | Database.update_with | nyxus | 32 | reference | 504,658 | 504,618 | -40 |
| update-missing | Database.update_with | hylix | 32 | reference | 834,180 | 672,300 | -161,880 |
| update-missing | Database.update_with | minima | 32 | reference | 504,722 | 504,751 | +29 |
| update-missing | Database.update_with | nyxus | 32 | reference | 504,963 | 504,944 | -19 |
| update-same | Database.update_with | hylix | 32 | reference | 840,663 | 1,002,838 | +162,175 |
| update-same | Database.update_with | minima | 32 | reference | 667,768 | 667,492 | -276 |
| update-same | Database.update_with | nyxus | 32 | reference | 505,171 | 505,361 | +190 |
| update-score-only | Database.update_with | hylix | 32 | reference | 869,958 | 1,032,172 | +162,214 |
| update-score-only | Database.update_with | hylix | 1024 | reference | 1,838,443 | 2,000,657 | +162,214 |
| update-score-only | Database.update_with | minima | 32 | reference | 669,238 | 668,997 | -241 |
| update-score-only | Database.update_with | minima | 1024 | reference | 1,149,790 | 1,149,549 | -241 |
| update-score-only | Database.update_with | nyxus | 32 | reference | 506,641 | 506,866 | +225 |
| update-score-only | Database.update_with | nyxus | 1024 | reference | 987,193 | 987,420 | +227 |
| upsert-all-indexes | Database.upsert | hylix | 32 | reference | 940,372 | 1,102,994 | +162,622 |
| upsert-all-indexes | Database.upsert | minima | 32 | reference | 674,642 | 674,480 | -162 |
| upsert-all-indexes | Database.upsert | nyxus | 32 | reference | 512,103 | 512,599 | +496 |
| upsert-batch-0 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 342,695 | 422,827 | +80,132 |
| upsert-batch-0 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 261,984 | 261,832 | -152 |
| upsert-batch-0 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 261,992 | 261,840 | -152 |
| upsert-batch-1 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | reference | 907,103 | 1,069,695 | +162,592 |
| upsert-batch-1 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,004,350 | 1,004,134 | -216 |
| upsert-batch-1 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 845,167 | 845,415 | +248 |
| upsert-batch-100 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | flat | 9,171,360 | 9,588,247 | +416,887 |
| upsert-batch-100 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 3,074,496 | 3,037,353 | -37,143 |
| upsert-batch-100 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | flat | 2,822,637 | 3,226,142 | +403,505 |
| upsert-batch-16 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | hylix | 32 | flat | 2,015,496 | 2,228,797 | +213,301 |
| upsert-batch-16 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | minima | 32 | reference | 1,279,137 | 1,273,326 | -5,811 |
| upsert-batch-16 | Database.upsert_many, BatchCounts.len, BatchCounts.is_empty | nyxus | 32 | reference | 1,105,359 | 1,108,247 | +2,888 |
| upsert-batch-failure-0 | Database.upsert_many | hylix | 32 | reference | 909,494 | 748,328 | -161,166 |
| upsert-batch-failure-0 | Database.upsert_many | minima | 32 | reference | 580,091 | 579,999 | -92 |
| upsert-batch-failure-0 | Database.upsert_many | nyxus | 32 | reference | 578,851 | 578,875 | +24 |
| upsert-batch-failure-15 | Database.upsert_many | hylix | 32 | reference | 2,641,514 | 2,841,212 | +199,698 |
| upsert-batch-failure-15 | Database.upsert_many | minima | 32 | reference | 1,328,721 | 1,323,949 | -4,772 |
| upsert-batch-failure-15 | Database.upsert_many | nyxus | 32 | flat | 1,125,252 | 1,131,930 | +6,678 |
| upsert-batch-failure-7 | Database.upsert_many | hylix | 32 | reference | 1,747,304 | 1,926,311 | +179,007 |
| upsert-batch-failure-7 | Database.upsert_many | minima | 32 | reference | 1,182,935 | 1,180,659 | -2,276 |
| upsert-batch-failure-7 | Database.upsert_many | nyxus | 32 | flat | 1,002,002 | 1,005,256 | +3,254 |
| upsert-batch-suffix | Database.upsert_many | hylix | 32 | flat | 1,381,067 | 1,561,167 | +180,100 |
| upsert-batch-suffix | Database.upsert_many | minima | 32 | reference | 1,147,608 | 1,145,154 | -2,454 |
| upsert-batch-suffix | Database.upsert_many | nyxus | 32 | reference | 981,661 | 982,965 | +1,304 |
| upsert-invalid | Database.upsert | hylix | 32 | reference | 835,346 | 674,134 | -161,212 |
| upsert-invalid | Database.upsert | minima | 32 | reference | 505,907 | 505,747 | -160 |
| upsert-invalid | Database.upsert | nyxus | 32 | reference | 504,707 | 504,655 | -52 |
| upsert-missing | Database.upsert | hylix | 32 | reference | 905,333 | 1,067,920 | +162,587 |
| upsert-missing | Database.upsert | minima | 32 | reference | 998,504 | 998,294 | -210 |
| upsert-missing | Database.upsert | nyxus | 32 | reference | 839,385 | 839,619 | +234 |
| upsert-same | Database.upsert | hylix | 32 | reference | 840,676 | 1,003,159 | +162,483 |
| upsert-same | Database.upsert | minima | 32 | reference | 667,785 | 667,473 | -312 |
| upsert-same | Database.upsert | nyxus | 32 | reference | 505,220 | 505,592 | +372 |
| upsert-score-only | Database.upsert | hylix | 32 | reference | 869,971 | 1,032,493 | +162,522 |
| upsert-score-only | Database.upsert | hylix | 1024 | reference | 1,838,456 | 2,000,978 | +162,522 |
| upsert-score-only | Database.upsert | minima | 32 | reference | 669,255 | 668,978 | -277 |
| upsert-score-only | Database.upsert | minima | 1024 | reference | 1,149,807 | 1,149,530 | -277 |
| upsert-score-only | Database.upsert | nyxus | 32 | reference | 506,690 | 507,097 | +407 |
| upsert-score-only | Database.upsert | nyxus | 1024 | reference | 987,242 | 987,649 | +407 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 685,030 | 659,218 | -25,812 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 1024 | flat | 4,389,997 | 3,642,597 | -747,400 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 650,504 | 633,728 | -16,776 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 1024 | reference | 3,111,433 | 2,577,259 | -534,174 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 430,564 | 427,831 | -2,733 |
| visit-all | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 1024 | reference | 1,118,287 | 1,029,676 | -88,611 |
| visit-bounded | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 623,675 | 617,014 | -6,661 |
| visit-bounded | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 600,468 | 596,719 | -3,749 |
| visit-bounded | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 427,228 | 426,647 | -581 |
| visit-empty | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 935,009 | 933,647 | -1,362 |
| visit-empty | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 423,179 | 423,119 | -60 |
| visit-empty | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 423,027 | 423,078 | +51 |
| visit-filter | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 657,439 | 641,131 | -16,308 |
| visit-filter | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 628,611 | 618,267 | -10,344 |
| visit-filter | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 431,169 | 429,696 | -1,473 |
| visit-mapper-first | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 600,363 | 598,529 | -1,834 |
| visit-mapper-first | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 504,836 | 504,547 | -289 |
| visit-mapper-first | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 422,900 | 423,076 | +176 |
| visit-mapper-third | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 605,643 | 602,281 | -3,362 |
| visit-mapper-third | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 588,968 | 587,639 | -1,329 |
| visit-mapper-third | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 423,296 | 423,302 | +6 |
| visit-prefix | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 619,271 | 612,001 | -7,270 |
| visit-prefix | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 600,412 | 596,399 | -4,013 |
| visit-prefix | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 425,406 | 424,894 | -512 |
| visit-zero | TableRead.visit_rows, Iterator.next, Iterator.fused | hylix | 32 | reference | 589,528 | 589,228 | -300 |
| visit-zero | TableRead.visit_rows, Iterator.next, Iterator.fused | minima | 32 | reference | 422,620 | 422,957 | +337 |
| visit-zero | TableRead.visit_rows, Iterator.next, Iterator.fused | nyxus | 32 | reference | 422,627 | 422,949 | +322 |

The reference is selected per measured point by executed instructions, including page charges. Upgrade management/compilation debits are excluded from that column and shown separately below. The selected layout need not minimize compilation or total debit. Gaps include validation, ownership/layout and coordination; they are not all generic-dispatch cost.

### Upgrade execution and management debits

All instruction columns below retain the same selected direct layout. Management is total execution debit minus finished replicated execution, not a second addition of page costs. Cold/warm compilation differs; totals are observed charges, not a migration-scaling estimate.

| Case | Engine | N | Direct executed | Direct management | Direct total | Ashroot executed | Ashroot management | Ashroot total |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| migration-12 | hylix | 32 | 19,776,398 | 3,695,150,000 | 3,714,926,398 | 43,460,020 | 9,532,946,000 | 9,576,406,020 |
| migration-12 | nyxus | 32 | 35,097,946 | 3,624,938,000 | 3,660,035,946 | 125,279,741 | 9,401,798,000 | 9,527,077,741 |
| migration-20 | hylix | 32 | 20,822,135 | 56,751,500 | 77,573,635 | 42,906,345 | 115,129,460 | 158,035,805 |
| migration-20 | hylix | 1024 | 91,428,302 | 56,751,500 | 148,179,802 | 114,566,383 | 115,129,460 | 229,695,843 |
| migration-20 | minima | 32 | 41,071,887 | 3,673,598,000 | 3,714,669,887 | 166,678,982 | 9,690,830,000 | 9,857,508,982 |
| migration-20 | minima | 1024 | 76,652,105 | 56,535,980 | 133,188,085 | 201,873,979 | 116,708,300 | 318,582,279 |
| migration-20 | nyxus | 32 | 35,495,972 | 56,049,380 | 91,545,352 | 125,404,103 | 113,817,980 | 239,222,083 |
| migration-20 | nyxus | 1024 | 69,356,241 | 56,049,380 | 125,405,621 | 159,555,159 | 113,817,980 | 273,373,139 |
| migration-21 | hylix | 32 | 19,553,146 | 56,751,500 | 76,304,646 | 44,056,888 | 115,129,460 | 159,186,348 |
| migration-21 | hylix | 1024 | 28,271,098 | 56,751,500 | 85,022,598 | 142,924,671 | 115,129,460 | 258,054,131 |
| migration-21 | minima | 32 | 40,848,542 | 56,535,980 | 97,384,522 | 166,738,150 | 116,708,300 | 283,446,450 |
| migration-21 | minima | 1024 | 45,886,151 | 56,535,980 | 102,422,131 | 192,403,594 | 116,708,300 | 309,111,894 |
| migration-21 | nyxus | 32 | 35,103,175 | 56,049,380 | 91,152,555 | 125,270,428 | 113,817,980 | 239,088,408 |
| migration-21 | nyxus | 1024 | 38,503,513 | 56,049,380 | 94,552,893 | 148,879,578 | 113,817,980 | 262,697,558 |
| migration-22 | hylix | 32 | 19,553,146 | 56,751,500 | 76,304,646 | 43,234,384 | 115,129,460 | 158,363,844 |
| migration-22 | hylix | 1024 | 28,271,098 | 56,751,500 | 85,022,598 | 121,697,602 | 115,129,460 | 236,827,062 |
| migration-22 | minima | 32 | 40,848,670 | 56,535,980 | 97,384,650 | 166,738,368 | 116,708,300 | 283,446,668 |
| migration-22 | minima | 1024 | 45,890,247 | 56,535,980 | 102,426,227 | 192,411,748 | 116,708,300 | 309,120,048 |
| migration-22 | nyxus | 32 | 35,103,303 | 56,049,380 | 91,152,683 | 125,284,121 | 113,817,980 | 239,102,101 |
| migration-22 | nyxus | 1024 | 38,507,609 | 56,049,380 | 94,556,989 | 147,903,960 | 113,817,980 | 261,721,940 |
| migration-23 | hylix | 32 | 19,398,677 | 56,751,500 | 76,150,177 | 41,539,149 | 115,129,460 | 156,668,609 |
| migration-23 | minima | 32 | 40,508,477 | 56,535,980 | 97,044,457 | 166,118,315 | 116,708,300 | 282,826,615 |
| migration-23 | nyxus | 32 | 35,060,499 | 56,049,380 | 91,109,879 | 124,965,867 | 113,817,980 | 238,783,847 |
| migration-24 | hylix | 32 | 21,052,568 | 56,751,500 | 77,804,068 | 44,365,151 | 115,129,460 | 159,494,611 |
| migration-24 | hylix | 1024 | 96,002,255 | 56,751,500 | 152,753,755 | 160,995,258 | 115,129,460 | 276,124,718 |
| migration-24 | minima | 32 | 41,100,030 | 56,535,980 | 97,636,010 | 167,132,631 | 116,708,300 | 283,840,931 |
| migration-24 | minima | 1024 | 77,837,052 | 56,535,980 | 134,373,032 | 212,166,350 | 116,708,300 | 328,874,650 |
| migration-24 | nyxus | 32 | 35,505,301 | 56,049,380 | 91,554,681 | 125,494,375 | 113,817,980 | 239,312,355 |
| migration-24 | nyxus | 1024 | 70,399,726 | 56,049,380 | 126,449,106 | 165,402,009 | 113,817,980 | 279,219,989 |
| migration-26 | hylix | 32 | 20,000,513 | 56,751,500 | 76,752,013 | 42,151,809 | 115,129,460 | 157,281,269 |
| migration-26 | minima | 32 | 40,941,912 | 56,535,980 | 97,477,892 | 166,576,711 | 116,708,300 | 283,285,011 |
| migration-26 | nyxus | 32 | 35,300,040 | 56,049,380 | 91,349,420 | 125,216,852 | 113,817,980 | 239,034,832 |
| migration-bad-final-parent | hylix | 32 | 18,318,981 | 56,751,500 | 75,070,481 | 35,122,106 | 115,129,460 | 150,251,566 |
| migration-bad-final-parent | hylix | 1024 | 106,775,445 | 56,751,500 | 163,526,945 | 143,345,367 | 115,129,460 | 258,474,827 |
| migration-bad-final-parent | minima | 32 | 29,054,950 | 56,535,980 | 85,590,930 | 122,950,258 | 116,708,300 | 239,658,558 |
| migration-bad-final-parent | minima | 1024 | 72,744,007 | 56,535,980 | 129,279,987 | 165,324,304 | 116,708,300 | 282,032,604 |
| migration-bad-final-parent | nyxus | 32 | 25,221,727 | 56,049,380 | 81,271,107 | 93,127,617 | 113,817,980 | 206,945,597 |
| migration-bad-final-parent | nyxus | 1024 | 63,515,578 | 56,049,380 | 119,564,958 | 132,210,066 | 113,817,980 | 246,028,046 |
| migration-late-trap | hylix | 32 | 17,541,240 | 56,751,500 | 74,292,740 | 38,266,872 | 115,129,460 | 153,396,332 |
| migration-late-trap | hylix | 1024 | 26,259,192 | 56,751,500 | 83,010,692 | 137,134,655 | 115,129,460 | 252,264,115 |
| migration-late-trap | minima | 32 | 34,621,764 | 56,535,980 | 91,157,744 | 144,367,994 | 116,708,300 | 261,076,294 |
| migration-late-trap | minima | 1024 | 39,659,373 | 56,535,980 | 96,195,353 | 170,033,438 | 116,708,300 | 286,741,738 |
| migration-late-trap | nyxus | 32 | 29,763,042 | 56,049,380 | 85,812,422 | 108,511,077 | 113,817,980 | 222,329,057 |
| migration-late-trap | nyxus | 1024 | 33,163,380 | 56,049,380 | 89,212,760 | 132,120,227 | 113,817,980 | 245,938,207 |
| migration-mapper-refusal | hylix | 32 | 16,296,519 | 56,751,500 | 73,048,019 | 30,222,815 | 115,129,460 | 145,352,275 |
| migration-mapper-refusal | hylix | 1024 | 16,443,563 | 56,751,500 | 73,195,063 | 30,361,284 | 115,129,460 | 145,490,744 |
| migration-mapper-refusal | minima | 32 | 28,074,475 | 56,535,980 | 84,610,455 | 99,735,098 | 116,708,300 | 216,443,398 |
| migration-mapper-refusal | minima | 1024 | 29,209,001 | 56,535,980 | 85,744,981 | 100,870,346 | 116,708,300 | 217,578,646 |
| migration-mapper-refusal | nyxus | 32 | 24,711,120 | 56,049,380 | 80,760,500 | 74,972,068 | 113,817,980 | 188,790,048 |
| migration-mapper-refusal | nyxus | 1024 | 26,306,924 | 56,049,380 | 82,356,304 | 76,452,150 | 113,817,980 | 190,270,130 |

### Same-image prepared compositions

| API case | Prepared component | Engine | Image role | N | API minus component instructions |
| --- | --- | --- | --- | ---: | ---: |
| insert-table-0 | component-primary | nyxus | ashroot | 32 | +290 |
| insert-table-0 | component-primary | nyxus | ashroot | 1024 | +254 |
| insert-table-2 | component-composed-five | nyxus | ashroot | 32 | +756 |
| insert-table-2 | component-composed-five | nyxus | ashroot | 1024 | +720 |
| insert-four-minimum | component-composed-five | nyxus | ashroot | 32 | +756 |
| insert-table-0 | component-primary | hylix | ashroot | 32 | +164,748 |
| insert-table-0 | component-primary | hylix | ashroot | 1024 | +165,747 |
| insert-table-2 | component-composed-five | hylix | ashroot | 32 | +165,391 |
| insert-table-2 | component-composed-five | hylix | ashroot | 1024 | +242,962 |
| insert-four-minimum | component-composed-five | hylix | ashroot | 32 | +165,391 |
| insert-table-0 | component-primary | minima | ashroot | 32 | +265 |
| insert-table-0 | component-primary | minima | ashroot | 1024 | +301 |
| insert-table-2 | component-composed-five | minima | ashroot | 32 | +670 |
| insert-table-2 | component-composed-five | minima | ashroot | 1024 | +706 |
| insert-four-minimum | component-composed-five | minima | ashroot | 32 | +670 |
| insert-table-0 | component-primary | nyxus | reference | 32 | +215 |
| insert-table-0 | component-primary | nyxus | reference | 1024 | +179 |
| insert-table-2 | component-composed-five | nyxus | reference | 32 | +536 |
| insert-table-2 | component-composed-five | nyxus | reference | 1024 | +536 |
| insert-four-minimum | component-composed-five | nyxus | reference | 32 | +536 |
| insert-table-0 | component-primary | nyxus | flat | 32 | +215 |
| insert-table-0 | component-primary | nyxus | flat | 1024 | +179 |
| insert-table-2 | component-composed-five | nyxus | flat | 32 | +536 |
| insert-table-2 | component-composed-five | nyxus | flat | 1024 | +536 |
| insert-four-minimum | component-composed-five | nyxus | flat | 32 | +536 |
| insert-table-0 | component-primary | hylix | reference | 32 | +2,197 |
| insert-table-0 | component-primary | hylix | reference | 1024 | +3,196 |
| insert-table-2 | component-composed-five | hylix | reference | 32 | +2,295 |
| insert-table-2 | component-composed-five | hylix | reference | 1024 | +79,791 |
| insert-four-minimum | component-composed-five | hylix | reference | 32 | +2,295 |
| insert-table-0 | component-primary | hylix | flat | 32 | +26,278 |
| insert-table-0 | component-primary | hylix | flat | 1024 | +28,019 |
| insert-table-2 | component-composed-five | hylix | flat | 32 | +18,892 |
| insert-table-2 | component-composed-five | hylix | flat | 1024 | +26,884 |
| insert-four-minimum | component-composed-five | hylix | flat | 32 | +18,892 |
| insert-table-0 | component-primary | minima | reference | 32 | +133 |
| insert-table-0 | component-primary | minima | reference | 1024 | +169 |
| insert-table-2 | component-composed-five | minima | reference | 32 | +779 |
| insert-table-2 | component-composed-five | minima | reference | 1024 | +815 |
| insert-four-minimum | component-composed-five | minima | reference | 32 | +779 |
| insert-table-0 | component-primary | minima | flat | 32 | +133 |
| insert-table-0 | component-primary | minima | flat | 1024 | +169 |
| insert-table-2 | component-composed-five | minima | flat | 32 | +779 |
| insert-table-2 | component-composed-five | minima | flat | 1024 | +815 |
| insert-four-minimum | component-composed-five | minima | flat | 32 | +779 |

Components measure prepared structural work inside the same image; they are separate from the complete integrity reference. Individual primary and Set samples are never summed. The one-index composed control is unavailable.

Every measured point includes a logical cost contract in report.json. Exact row installations and per-step index-entry deltas are derived independently; traps and conditional guards receive no invented universal count.

## Matched variant changes

| Baseline → variant | Case | Engine | Role | N | Instruction delta |
| --- | --- | --- | --- | ---: | ---: |
| baseline → final | frame-hit | nyxus | ashroot | 32 | +0 |
| baseline → final | frame-hit | nyxus | ashroot | 1024 | +0 |
| baseline → final | read-empty-hit | nyxus | ashroot | 32 | +0 |
| baseline → final | read-empty-hit | nyxus | ashroot | 1024 | +0 |
| baseline → final | db-with-row-hit | nyxus | ashroot | 32 | -2 |
| baseline → final | db-with-row-hit | nyxus | ashroot | 1024 | -2 |
| baseline → final | db-with-row-miss | nyxus | ashroot | 32 | -2 |
| baseline → final | table-with-row-hit | nyxus | ashroot | 32 | +0 |
| baseline → final | table-with-row-hit | nyxus | ashroot | 1024 | +0 |
| baseline → final | table-with-row-miss | nyxus | ashroot | 32 | +0 |
| baseline → final | db-contains-hit | nyxus | ashroot | 32 | -2 |
| baseline → final | db-contains-hit | nyxus | ashroot | 1024 | -2 |
| baseline → final | db-contains-miss | nyxus | ashroot | 32 | -2 |
| baseline → final | table-contains-hit | nyxus | ashroot | 32 | +0 |
| baseline → final | table-contains-hit | nyxus | ashroot | 1024 | +0 |
| baseline → final | table-contains-miss | nyxus | ashroot | 32 | +0 |
| baseline → final | length-nonempty | nyxus | ashroot | 32 | +0 |
| baseline → final | length-nonempty | nyxus | ashroot | 1024 | +0 |
| baseline → final | length-zero | nyxus | ashroot | 32 | +0 |
| baseline → final | empty-nonempty | nyxus | ashroot | 32 | +0 |
| baseline → final | empty-nonempty | nyxus | ashroot | 1024 | +0 |
| baseline → final | empty-zero | nyxus | ashroot | 32 | +0 |
| baseline → final | scan-keys-all | nyxus | ashroot | 32 | +0 |
| baseline → final | scan-keys-all | nyxus | ashroot | 1024 | +0 |
| baseline → final | scan-keys-zero | nyxus | ashroot | 32 | +0 |
| baseline → final | scan-keys-bounded | nyxus | ashroot | 32 | +0 |
| baseline → final | scan-keys-after | nyxus | ashroot | 32 | +0 |
| baseline → final | scan-keys-reversed | nyxus | ashroot | 32 | +0 |
| baseline → final | scan-keys-empty | nyxus | ashroot | 32 | +0 |
| baseline → final | scan-keys-bad-kind | nyxus | ashroot | 32 | +0 |
| baseline → final | rows-all | nyxus | ashroot | 32 | +0 |
| baseline → final | rows-all | nyxus | ashroot | 1024 | +0 |
| baseline → final | rows-prefix | nyxus | ashroot | 32 | +0 |
| baseline → final | rows-zero | nyxus | ashroot | 32 | +0 |
| baseline → final | rows-filter | nyxus | ashroot | 32 | +0 |
| baseline → final | rows-mapper-first | nyxus | ashroot | 32 | +0 |
| baseline → final | rows-mapper-third | nyxus | ashroot | 32 | +0 |
| baseline → final | rows-empty | nyxus | ashroot | 32 | +0 |
| baseline → final | rows-bounded | nyxus | ashroot | 32 | +0 |
| baseline → final | visit-all | nyxus | ashroot | 32 | +0 |
| baseline → final | visit-all | nyxus | ashroot | 1024 | +0 |
| baseline → final | visit-prefix | nyxus | ashroot | 32 | +0 |
| baseline → final | visit-zero | nyxus | ashroot | 32 | +0 |
| baseline → final | visit-filter | nyxus | ashroot | 32 | +0 |
| baseline → final | visit-mapper-first | nyxus | ashroot | 32 | +0 |
| baseline → final | visit-mapper-third | nyxus | ashroot | 32 | +0 |
| baseline → final | visit-empty | nyxus | ashroot | 32 | +0 |
| baseline → final | visit-bounded | nyxus | ashroot | 32 | +0 |
| baseline → final | lookup-ordered | nyxus | ashroot | 32 | +0 |
| baseline → final | lookup-prefix | nyxus | ashroot | 32 | +0 |
| baseline → final | lookup-take | nyxus | ashroot | 32 | +0 |
| baseline → final | lookup-zero | nyxus | ashroot | 32 | +0 |
| baseline → final | lookup-filter | nyxus | ashroot | 32 | +0 |
| baseline → final | lookup-error | nyxus | ashroot | 32 | +0 |
| baseline → final | rows-hint-initial | nyxus | ashroot | 32 | +0 |
| baseline → final | rows-hint-partial | nyxus | ashroot | 32 | +0 |
| baseline → final | rows-hint-filter | nyxus | ashroot | 32 | +0 |
| baseline → final | rows-hint-exhausted | nyxus | ashroot | 32 | +0 |
| baseline → final | lookup-hint-initial | nyxus | ashroot | 32 | +0 |
| baseline → final | lookup-hint-partial | nyxus | ashroot | 32 | +0 |
| baseline → final | lookup-hint-filter | nyxus | ashroot | 32 | +0 |
| baseline → final | lookup-hint-exhausted | nyxus | ashroot | 32 | +0 |
| baseline → final | entries-hint-initial | nyxus | ashroot | 32 | +0 |
| baseline → final | entries-hint-partial | nyxus | ashroot | 32 | +0 |
| baseline → final | entries-hint-filter | nyxus | ashroot | 32 | +0 |
| baseline → final | entries-hint-exhausted | nyxus | ashroot | 32 | +0 |
| baseline → final | index-view | nyxus | ashroot | 32 | +0 |
| baseline → final | query-view | nyxus | ashroot | 32 | +0 |
| baseline → final | custom-query | nyxus | ashroot | 32 | +0 |
| baseline → final | index-length | nyxus | ashroot | 32 | +0 |
| baseline → final | index-length | nyxus | ashroot | 1024 | +0 |
| baseline → final | index-length-zero | nyxus | ashroot | 32 | +0 |
| baseline → final | index-empty | nyxus | ashroot | 32 | +0 |
| baseline → final | index-empty | nyxus | ashroot | 1024 | +0 |
| baseline → final | index-empty-zero | nyxus | ashroot | 32 | +0 |
| baseline → final | index-first-hit | nyxus | ashroot | 32 | +0 |
| baseline → final | index-first-miss | nyxus | ashroot | 32 | +0 |
| baseline → final | index-first-name | nyxus | ashroot | 32 | +0 |
| baseline → final | index-scan-score | nyxus | ashroot | 32 | +0 |
| baseline → final | index-scan-score | nyxus | ashroot | 1024 | +0 |
| baseline → final | index-scan-zero | nyxus | ashroot | 32 | +0 |
| baseline → final | index-scan-country-after | nyxus | ashroot | 32 | +0 |
| baseline → final | index-scan-text | nyxus | ashroot | 32 | +0 |
| baseline → final | index-scan-bounds | nyxus | ashroot | 32 | +0 |
| baseline → final | index-scan-empty | nyxus | ashroot | 32 | +0 |
| baseline → final | entries-score | nyxus | ashroot | 32 | +0 |
| baseline → final | entries-score | nyxus | ashroot | 1024 | +0 |
| baseline → final | entries-zero | nyxus | ashroot | 32 | +0 |
| baseline → final | entries-country-after | nyxus | ashroot | 32 | +0 |
| baseline → final | entries-text | nyxus | ashroot | 32 | +0 |
| baseline → final | entries-bounds | nyxus | ashroot | 32 | +0 |
| baseline → final | entries-empty | nyxus | ashroot | 32 | +0 |
| baseline → final | index-rows-score | nyxus | ashroot | 32 | +0 |
| baseline → final | index-rows-score | nyxus | ashroot | 1024 | +0 |
| baseline → final | index-rows-zero | nyxus | ashroot | 32 | +0 |
| baseline → final | index-rows-country-after | nyxus | ashroot | 32 | +0 |
| baseline → final | index-rows-text | nyxus | ashroot | 32 | +0 |
| baseline → final | index-rows-bounds | nyxus | ashroot | 32 | +0 |
| baseline → final | index-rows-empty | nyxus | ashroot | 32 | +0 |
| baseline → final | descending-tie-order | nyxus | ashroot | 32 | +0 |
| baseline → final | composite-range | nyxus | ashroot | 32 | +0 |
| baseline → final | insert-table-0 | nyxus | ashroot | 32 | -779 |
| baseline → final | insert-table-0 | nyxus | ashroot | 1024 | -1,153 |
| baseline → final | insert-table-1 | nyxus | ashroot | 32 | -828 |
| baseline → final | insert-table-2 | nyxus | ashroot | 32 | -1,067 |
| baseline → final | insert-table-2 | nyxus | ashroot | 1024 | -1,441 |
| baseline → final | insert-table-3 | nyxus | ashroot | 32 | -1,008 |
| baseline → final | insert-table-4 | nyxus | ashroot | 32 | -818 |
| baseline → final | insert-table-10 | nyxus | ashroot | 32 | -836 |
| baseline → final | insert-table-11 | nyxus | ashroot | 32 | -788 |
| baseline → final | insert-four-minimum | nyxus | ashroot | 32 | -1,067 |
| baseline → final | insert-duplicate | nyxus | ashroot | 32 | -35 |
| baseline → final | insert-invalid-age | nyxus | ashroot | 32 | -17 |
| baseline → final | insert-long-name | nyxus | ashroot | 32 | +0 |
| baseline → final | insert-unique | nyxus | ashroot | 32 | -33 |
| baseline → final | insert-sparse-absent | nyxus | ashroot | 32 | -822 |
| baseline → final | insert-missing-parent | nyxus | ashroot | 32 | -30 |
| baseline → final | insert-bad-canonical-null | nyxus | ashroot | 32 | -16 |
| baseline → final | insert-self-reference | nyxus | ashroot | 32 | +44 |
| baseline → final | replace-same | nyxus | ashroot | 32 | -1,013 |
| baseline → final | replace-score-only | nyxus | ashroot | 32 | -1,013 |
| baseline → final | replace-score-only | nyxus | ashroot | 1024 | -1,123 |
| baseline → final | replace-all-indexes | nyxus | ashroot | 32 | -1,013 |
| baseline → final | replace-missing | nyxus | ashroot | 32 | -82 |
| baseline → final | replace-invalid | nyxus | ashroot | 32 | -50 |
| baseline → final | upsert-same | nyxus | ashroot | 32 | -817 |
| baseline → final | upsert-score-only | nyxus | ashroot | 32 | -817 |
| baseline → final | upsert-score-only | nyxus | ashroot | 1024 | -941 |
| baseline → final | upsert-all-indexes | nyxus | ashroot | 32 | -817 |
| baseline → final | upsert-missing | nyxus | ashroot | 32 | -1,066 |
| baseline → final | upsert-invalid | nyxus | ashroot | 32 | -50 |
| baseline → final | update-same | nyxus | ashroot | 32 | -1,023 |
| baseline → final | update-score-only | nyxus | ashroot | 32 | -1,023 |
| baseline → final | update-score-only | nyxus | ashroot | 1024 | -1,137 |
| baseline → final | update-all-indexes | nyxus | ashroot | 32 | -1,023 |
| baseline → final | update-missing | nyxus | ashroot | 32 | -72 |
| baseline → final | update-invalid | nyxus | ashroot | 32 | -45 |
| baseline → final | update-factory-refusal | nyxus | ashroot | 32 | -43 |
| baseline → final | replace-unique-refusal | nyxus | ashroot | 32 | -16 |
| baseline → final | replace-sparse-absence | nyxus | ashroot | 32 | -744 |
| baseline → final | replace-sparse-presence | nyxus | ashroot | 32 | -823 |
| baseline → final | insert-batch-0 | nyxus | ashroot | 32 | +0 |
| baseline → final | insert-batch-1 | nyxus | ashroot | 32 | -1,061 |
| baseline → final | insert-batch-16 | nyxus | ashroot | 32 | -15,822 |
| baseline → final | insert-batch-100 | nyxus | ashroot | 32 | -113,299 |
| baseline → final | insert-batch-failure-0 | nyxus | ashroot | 32 | -68 |
| baseline → final | insert-batch-failure-7 | nyxus | ashroot | 32 | -6,816 |
| baseline → final | insert-batch-failure-15 | nyxus | ashroot | 32 | -14,942 |
| baseline → final | insert-batch-suffix | nyxus | ashroot | 32 | -6,764 |
| baseline → final | replace-batch-0 | nyxus | ashroot | 32 | +0 |
| baseline → final | replace-batch-1 | nyxus | ashroot | 32 | -823 |
| baseline → final | replace-batch-16 | nyxus | ashroot | 32 | -14,360 |
| baseline → final | replace-batch-100 | nyxus | ashroot | 32 | -97,039 |
| baseline → final | replace-batch-failure-0 | nyxus | ashroot | 32 | -64 |
| baseline → final | replace-batch-failure-7 | nyxus | ashroot | 32 | -6,207 |
| baseline → final | replace-batch-failure-15 | nyxus | ashroot | 32 | -13,490 |
| baseline → final | replace-batch-suffix | nyxus | ashroot | 32 | -6,159 |
| baseline → final | upsert-batch-0 | nyxus | ashroot | 32 | +0 |
| baseline → final | upsert-batch-1 | nyxus | ashroot | 32 | -1,062 |
| baseline → final | upsert-batch-16 | nyxus | ashroot | 32 | -15,838 |
| baseline → final | upsert-batch-100 | nyxus | ashroot | 32 | -113,399 |
| baseline → final | upsert-batch-failure-0 | nyxus | ashroot | 32 | -59 |
| baseline → final | upsert-batch-failure-7 | nyxus | ashroot | 32 | -6,202 |
| baseline → final | upsert-batch-failure-15 | nyxus | ashroot | 32 | -13,485 |
| baseline → final | upsert-batch-suffix | nyxus | ashroot | 32 | -6,771 |
| baseline → final | atomic-success | nyxus | ashroot | 32 | -1,947 |
| baseline → final | atomic-late-refusal | nyxus | ashroot | 32 | -1,104 |
| baseline → final | atomic-explicit-trap | nyxus | ashroot | 32 | -1,949 |
| baseline → final | atomic-factory-trap | nyxus | ashroot | 32 | -1,069 |
| baseline → final | remove-existing | nyxus | ashroot | 32 | -90,897 |
| baseline → final | remove-existing | nyxus | ashroot | 1024 | -91,145 |
| baseline → final | remove-missing | nyxus | ashroot | 32 | -152 |
| baseline → final | remove-effects-existing | nyxus | ashroot | 32 | -90,897 |
| baseline → final | remove-effects-existing | nyxus | ashroot | 1024 | -91,145 |
| baseline → final | remove-effects-missing | nyxus | ashroot | 32 | -152 |
| baseline → final | remove-many-two | nyxus | ashroot | 32 | +390 |
| baseline → final | remove-many-duplicates | nyxus | ashroot | 32 | +390 |
| baseline → final | remove-many-missing | nyxus | ashroot | 32 | -2 |
| baseline → final | clear-table | nyxus | ashroot | 32 | -386,369 |
| baseline → final | clear-table | nyxus | ashroot | 1024 | -14,391,787 |
| baseline → final | clear-table-empty | nyxus | ashroot | 32 | -6,628 |
| baseline → final | clear-table-zero-rows | nyxus | ashroot | 32 | -7 |
| baseline → final | clear-table-zero-edges | nyxus | ashroot | 32 | -84,127 |
| baseline → final | clear-table-zero-bytes | nyxus | ashroot | 32 | -7 |
| baseline → final | clear-table-bound-rows | nyxus | ashroot | 32 | -7 |
| baseline → final | clear-table-bound-bytes | nyxus | ashroot | 32 | -7 |
| baseline → final | clear-all | nyxus | ashroot | 32 | +976 |
| baseline → final | clear-all | nyxus | ashroot | 1024 | +976 |
| baseline → final | clear-all-empty | nyxus | ashroot | 32 | +976 |
| baseline → final | clear-all-zero-rows | nyxus | ashroot | 32 | +0 |
| baseline → final | clear-all-zero-bytes | nyxus | ashroot | 32 | +0 |
| baseline → final | clear-all-bound-rows | nyxus | ashroot | 32 | +458 |
| baseline → final | clear-all-bound-bytes | nyxus | ashroot | 32 | +458 |
| baseline → final | relationship-cascade | nyxus | ashroot | 32 | +462 |
| baseline → final | relationship-restrict | nyxus | ashroot | 32 | +0 |
| baseline → final | relationship-null | nyxus | ashroot | 32 | +231 |
| baseline → final | relationship-null-conflict | nyxus | ashroot | 32 | +0 |
| baseline → final | relationship-null-grouped | nyxus | ashroot | 32 | +462 |
| baseline → final | relationship-null-alias | nyxus | ashroot | 32 | +231 |
| baseline → final | relationship-cascade-bound-rows | nyxus | ashroot | 32 | +0 |
| baseline → final | relationship-cascade-bound-edges | nyxus | ashroot | 32 | +0 |
| baseline → final | relationship-cascade-bound-bytes | nyxus | ashroot | 32 | +0 |
| baseline → final | relationship-cycle-diamond | nyxus | ashroot | 32 | +691 |
| baseline → final | bind-full-world | nyxus | ashroot | 32 | +0 |
| baseline → final | create-attach-bind | nyxus | ashroot | 32 | +0 |
| baseline → final | planner-empty | nyxus | ashroot | 32 | +0 |
| baseline → final | planner-cascade | nyxus | ashroot | 32 | +0 |
| baseline → final | planner-restrict | nyxus | ashroot | 32 | +0 |
| baseline → final | planner-null | nyxus | ashroot | 32 | +0 |
| baseline → final | plan-accessors-empty | nyxus | ashroot | 32 | +0 |
| baseline → final | plan-accessors-cascade | nyxus | ashroot | 32 | +0 |
| baseline → final | plan-accessors-restrict | nyxus | ashroot | 32 | +0 |
| baseline → final | plan-accessors-null | nyxus | ashroot | 32 | +0 |
| baseline → final | text-empty | nyxus | ashroot | 32 | +0 |
| baseline → final | text-valid | nyxus | ashroot | 32 | +0 |
| baseline → final | text-utf8-full | nyxus | ashroot | 32 | +0 |
| baseline → final | text-overlength | nyxus | ashroot | 32 | +0 |
| baseline → final | key-codec | nyxus | ashroot | 32 | +0 |
| baseline → final | owning-projected | nyxus | ashroot | 32 | +0 |
| baseline → final | owning-body | nyxus | ashroot | 32 | +0 |
| baseline → final | owning-contains | nyxus | ashroot | 32 | +0 |
| baseline → final | owning-replace | nyxus | ashroot | 32 | -903 |
| baseline → final | component-primary-empty | nyxus | ashroot | 32 | +43 |
| baseline → final | component-primary | nyxus | ashroot | 32 | +33 |
| baseline → final | component-primary | nyxus | ashroot | 1024 | +35 |
| baseline → final | component-composed-five-empty | nyxus | ashroot | 32 | +43 |
| baseline → final | component-composed-five | nyxus | ashroot | 32 | +33 |
| baseline → final | component-composed-five | nyxus | ashroot | 1024 | +35 |
| baseline → final | component-validation | nyxus | ashroot | 32 | +0 |
| baseline → final | component-projections | nyxus | ashroot | 32 | +0 |
| baseline → final | component-index-0-empty | nyxus | ashroot | 32 | +0 |
| baseline → final | component-index-0 | nyxus | ashroot | 32 | +0 |
| baseline → final | component-index-0 | nyxus | ashroot | 1024 | +0 |
| baseline → final | component-index-1-empty | nyxus | ashroot | 32 | +0 |
| baseline → final | component-index-1 | nyxus | ashroot | 32 | +0 |
| baseline → final | component-index-1 | nyxus | ashroot | 1024 | +0 |
| baseline → final | component-index-2-empty | nyxus | ashroot | 32 | +0 |
| baseline → final | component-index-2 | nyxus | ashroot | 32 | +0 |
| baseline → final | component-index-2 | nyxus | ashroot | 1024 | +0 |
| baseline → final | component-index-3-empty | nyxus | ashroot | 32 | +0 |
| baseline → final | component-index-3 | nyxus | ashroot | 32 | +0 |
| baseline → final | component-index-3 | nyxus | ashroot | 1024 | +0 |
| baseline → final | component-unique-map | nyxus | ashroot | 32 | +0 |
| baseline → final | component-unique-set | nyxus | ashroot | 32 | +0 |
| baseline → final | component-sorted-build | nyxus | ashroot | 32 | +0 |
| baseline → final | migration-12 | nyxus | ashroot | 32 | +2,608 |
| baseline → final | migration-20 | nyxus | ashroot | 32 | +195 |
| baseline → final | migration-20 | nyxus | ashroot | 1024 | +195 |
| baseline → final | migration-21 | nyxus | ashroot | 32 | +2,578 |
| baseline → final | migration-21 | nyxus | ashroot | 1024 | +65,468 |
| baseline → final | migration-22 | nyxus | ashroot | 32 | +2,527 |
| baseline → final | migration-22 | nyxus | ashroot | 1024 | +63,433 |
| baseline → final | migration-23 | nyxus | ashroot | 32 | +195 |
| baseline → final | migration-24 | nyxus | ashroot | 32 | +1,417 |
| baseline → final | migration-24 | nyxus | ashroot | 1024 | +38,829 |
| baseline → final | migration-26 | nyxus | ashroot | 32 | +928 |
| baseline → final | migration-bad-final-parent | nyxus | ashroot | 32 | +1,417 |
| baseline → final | migration-bad-final-parent | nyxus | ashroot | 1024 | +38,829 |
| baseline → final | migration-late-trap | nyxus | ashroot | 32 | +2,578 |
| baseline → final | migration-late-trap | nyxus | ashroot | 1024 | +65,468 |
| baseline → final | migration-mapper-refusal | nyxus | ashroot | 32 | +183 |
| baseline → final | migration-mapper-refusal | nyxus | ashroot | 1024 | +183 |
| baseline → final | remove-missing-tiny-byte-budget | nyxus | ashroot | 32 | -198 |
| baseline → final | remove-present-tiny-byte-budget | nyxus | ashroot | 32 | -308 |
| baseline → final | remove-effects-missing-tiny-byte-budget | nyxus | ashroot | 32 | -198 |
| baseline → final | remove-effects-present-tiny-byte-budget | nyxus | ashroot | 32 | -308 |
| baseline → final | frame-hit | hylix | ashroot | 32 | +0 |
| baseline → final | frame-hit | hylix | ashroot | 1024 | +0 |
| baseline → final | read-empty-hit | hylix | ashroot | 32 | +0 |
| baseline → final | read-empty-hit | hylix | ashroot | 1024 | +0 |
| baseline → final | db-with-row-hit | hylix | ashroot | 32 | +0 |
| baseline → final | db-with-row-hit | hylix | ashroot | 1024 | +0 |
| baseline → final | db-with-row-miss | hylix | ashroot | 32 | +0 |
| baseline → final | table-with-row-hit | hylix | ashroot | 32 | +0 |
| baseline → final | table-with-row-hit | hylix | ashroot | 1024 | +0 |
| baseline → final | table-with-row-miss | hylix | ashroot | 32 | +0 |
| baseline → final | db-contains-hit | hylix | ashroot | 32 | +0 |
| baseline → final | db-contains-hit | hylix | ashroot | 1024 | +0 |
| baseline → final | db-contains-miss | hylix | ashroot | 32 | +0 |
| baseline → final | table-contains-hit | hylix | ashroot | 32 | +0 |
| baseline → final | table-contains-hit | hylix | ashroot | 1024 | +0 |
| baseline → final | table-contains-miss | hylix | ashroot | 32 | +0 |
| baseline → final | length-nonempty | hylix | ashroot | 32 | +0 |
| baseline → final | length-nonempty | hylix | ashroot | 1024 | +0 |
| baseline → final | length-zero | hylix | ashroot | 32 | +0 |
| baseline → final | empty-nonempty | hylix | ashroot | 32 | +0 |
| baseline → final | empty-nonempty | hylix | ashroot | 1024 | +0 |
| baseline → final | empty-zero | hylix | ashroot | 32 | +0 |
| baseline → final | scan-keys-all | hylix | ashroot | 32 | +0 |
| baseline → final | scan-keys-all | hylix | ashroot | 1024 | +0 |
| baseline → final | scan-keys-zero | hylix | ashroot | 32 | +0 |
| baseline → final | scan-keys-bounded | hylix | ashroot | 32 | +0 |
| baseline → final | scan-keys-after | hylix | ashroot | 32 | +0 |
| baseline → final | scan-keys-reversed | hylix | ashroot | 32 | +0 |
| baseline → final | scan-keys-empty | hylix | ashroot | 32 | +0 |
| baseline → final | scan-keys-bad-kind | hylix | ashroot | 32 | +0 |
| baseline → final | rows-all | hylix | ashroot | 32 | +0 |
| baseline → final | rows-all | hylix | ashroot | 1024 | +0 |
| baseline → final | rows-prefix | hylix | ashroot | 32 | +0 |
| baseline → final | rows-zero | hylix | ashroot | 32 | +0 |
| baseline → final | rows-filter | hylix | ashroot | 32 | +0 |
| baseline → final | rows-mapper-first | hylix | ashroot | 32 | +0 |
| baseline → final | rows-mapper-third | hylix | ashroot | 32 | +0 |
| baseline → final | rows-empty | hylix | ashroot | 32 | +0 |
| baseline → final | rows-bounded | hylix | ashroot | 32 | +0 |
| baseline → final | visit-all | hylix | ashroot | 32 | +0 |
| baseline → final | visit-all | hylix | ashroot | 1024 | +0 |
| baseline → final | visit-prefix | hylix | ashroot | 32 | +0 |
| baseline → final | visit-zero | hylix | ashroot | 32 | +0 |
| baseline → final | visit-filter | hylix | ashroot | 32 | +0 |
| baseline → final | visit-mapper-first | hylix | ashroot | 32 | +0 |
| baseline → final | visit-mapper-third | hylix | ashroot | 32 | +0 |
| baseline → final | visit-empty | hylix | ashroot | 32 | +0 |
| baseline → final | visit-bounded | hylix | ashroot | 32 | +0 |
| baseline → final | lookup-ordered | hylix | ashroot | 32 | +0 |
| baseline → final | lookup-prefix | hylix | ashroot | 32 | +0 |
| baseline → final | lookup-take | hylix | ashroot | 32 | +0 |
| baseline → final | lookup-zero | hylix | ashroot | 32 | +0 |
| baseline → final | lookup-filter | hylix | ashroot | 32 | +0 |
| baseline → final | lookup-error | hylix | ashroot | 32 | +0 |
| baseline → final | rows-hint-initial | hylix | ashroot | 32 | +0 |
| baseline → final | rows-hint-partial | hylix | ashroot | 32 | +0 |
| baseline → final | rows-hint-filter | hylix | ashroot | 32 | +0 |
| baseline → final | rows-hint-exhausted | hylix | ashroot | 32 | +0 |
| baseline → final | lookup-hint-initial | hylix | ashroot | 32 | +0 |
| baseline → final | lookup-hint-partial | hylix | ashroot | 32 | +0 |
| baseline → final | lookup-hint-filter | hylix | ashroot | 32 | +0 |
| baseline → final | lookup-hint-exhausted | hylix | ashroot | 32 | +0 |
| baseline → final | entries-hint-initial | hylix | ashroot | 32 | +0 |
| baseline → final | entries-hint-partial | hylix | ashroot | 32 | +0 |
| baseline → final | entries-hint-filter | hylix | ashroot | 32 | +0 |
| baseline → final | entries-hint-exhausted | hylix | ashroot | 32 | +0 |
| baseline → final | index-view | hylix | ashroot | 32 | +0 |
| baseline → final | query-view | hylix | ashroot | 32 | +0 |
| baseline → final | custom-query | hylix | ashroot | 32 | +0 |
| baseline → final | index-length | hylix | ashroot | 32 | +0 |
| baseline → final | index-length | hylix | ashroot | 1024 | +0 |
| baseline → final | index-length-zero | hylix | ashroot | 32 | +0 |
| baseline → final | index-empty | hylix | ashroot | 32 | +0 |
| baseline → final | index-empty | hylix | ashroot | 1024 | +0 |
| baseline → final | index-empty-zero | hylix | ashroot | 32 | +0 |
| baseline → final | index-first-hit | hylix | ashroot | 32 | +0 |
| baseline → final | index-first-miss | hylix | ashroot | 32 | +0 |
| baseline → final | index-first-name | hylix | ashroot | 32 | +0 |
| baseline → final | index-scan-score | hylix | ashroot | 32 | +0 |
| baseline → final | index-scan-score | hylix | ashroot | 1024 | +0 |
| baseline → final | index-scan-zero | hylix | ashroot | 32 | +0 |
| baseline → final | index-scan-country-after | hylix | ashroot | 32 | +0 |
| baseline → final | index-scan-text | hylix | ashroot | 32 | +0 |
| baseline → final | index-scan-bounds | hylix | ashroot | 32 | +0 |
| baseline → final | index-scan-empty | hylix | ashroot | 32 | +0 |
| baseline → final | entries-score | hylix | ashroot | 32 | +0 |
| baseline → final | entries-score | hylix | ashroot | 1024 | +0 |
| baseline → final | entries-zero | hylix | ashroot | 32 | +0 |
| baseline → final | entries-country-after | hylix | ashroot | 32 | +0 |
| baseline → final | entries-text | hylix | ashroot | 32 | +0 |
| baseline → final | entries-bounds | hylix | ashroot | 32 | +0 |
| baseline → final | entries-empty | hylix | ashroot | 32 | +0 |
| baseline → final | index-rows-score | hylix | ashroot | 32 | +0 |
| baseline → final | index-rows-score | hylix | ashroot | 1024 | +0 |
| baseline → final | index-rows-zero | hylix | ashroot | 32 | +0 |
| baseline → final | index-rows-country-after | hylix | ashroot | 32 | +0 |
| baseline → final | index-rows-text | hylix | ashroot | 32 | +0 |
| baseline → final | index-rows-bounds | hylix | ashroot | 32 | +0 |
| baseline → final | index-rows-empty | hylix | ashroot | 32 | +0 |
| baseline → final | descending-tie-order | hylix | ashroot | 32 | +0 |
| baseline → final | composite-range | hylix | ashroot | 32 | +0 |
| baseline → final | insert-table-0 | hylix | ashroot | 32 | +0 |
| baseline → final | insert-table-0 | hylix | ashroot | 1024 | +0 |
| baseline → final | insert-table-1 | hylix | ashroot | 32 | +0 |
| baseline → final | insert-table-2 | hylix | ashroot | 32 | +0 |
| baseline → final | insert-table-2 | hylix | ashroot | 1024 | +0 |
| baseline → final | insert-table-3 | hylix | ashroot | 32 | +0 |
| baseline → final | insert-table-4 | hylix | ashroot | 32 | +0 |
| baseline → final | insert-table-10 | hylix | ashroot | 32 | +0 |
| baseline → final | insert-table-11 | hylix | ashroot | 32 | +0 |
| baseline → final | insert-four-minimum | hylix | ashroot | 32 | +0 |
| baseline → final | insert-duplicate | hylix | ashroot | 32 | +0 |
| baseline → final | insert-invalid-age | hylix | ashroot | 32 | +0 |
| baseline → final | insert-long-name | hylix | ashroot | 32 | +0 |
| baseline → final | insert-unique | hylix | ashroot | 32 | +0 |
| baseline → final | insert-sparse-absent | hylix | ashroot | 32 | +0 |
| baseline → final | insert-missing-parent | hylix | ashroot | 32 | +0 |
| baseline → final | insert-bad-canonical-null | hylix | ashroot | 32 | +0 |
| baseline → final | insert-self-reference | hylix | ashroot | 32 | +0 |
| baseline → final | replace-same | hylix | ashroot | 32 | +0 |
| baseline → final | replace-score-only | hylix | ashroot | 32 | +0 |
| baseline → final | replace-score-only | hylix | ashroot | 1024 | +0 |
| baseline → final | replace-all-indexes | hylix | ashroot | 32 | +0 |
| baseline → final | replace-missing | hylix | ashroot | 32 | +0 |
| baseline → final | replace-invalid | hylix | ashroot | 32 | +0 |
| baseline → final | upsert-same | hylix | ashroot | 32 | +0 |
| baseline → final | upsert-score-only | hylix | ashroot | 32 | +0 |
| baseline → final | upsert-score-only | hylix | ashroot | 1024 | +0 |
| baseline → final | upsert-all-indexes | hylix | ashroot | 32 | +0 |
| baseline → final | upsert-missing | hylix | ashroot | 32 | +0 |
| baseline → final | upsert-invalid | hylix | ashroot | 32 | +0 |
| baseline → final | update-same | hylix | ashroot | 32 | +0 |
| baseline → final | update-score-only | hylix | ashroot | 32 | +0 |
| baseline → final | update-score-only | hylix | ashroot | 1024 | +0 |
| baseline → final | update-all-indexes | hylix | ashroot | 32 | +0 |
| baseline → final | update-missing | hylix | ashroot | 32 | +0 |
| baseline → final | update-invalid | hylix | ashroot | 32 | +0 |
| baseline → final | update-factory-refusal | hylix | ashroot | 32 | +0 |
| baseline → final | replace-unique-refusal | hylix | ashroot | 32 | +0 |
| baseline → final | replace-sparse-absence | hylix | ashroot | 32 | +0 |
| baseline → final | replace-sparse-presence | hylix | ashroot | 32 | +0 |
| baseline → final | insert-batch-0 | hylix | ashroot | 32 | +0 |
| baseline → final | insert-batch-1 | hylix | ashroot | 32 | +0 |
| baseline → final | insert-batch-16 | hylix | ashroot | 32 | +0 |
| baseline → final | insert-batch-100 | hylix | ashroot | 32 | +0 |
| baseline → final | insert-batch-failure-0 | hylix | ashroot | 32 | +0 |
| baseline → final | insert-batch-failure-7 | hylix | ashroot | 32 | +0 |
| baseline → final | insert-batch-failure-15 | hylix | ashroot | 32 | +0 |
| baseline → final | insert-batch-suffix | hylix | ashroot | 32 | +0 |
| baseline → final | replace-batch-0 | hylix | ashroot | 32 | +0 |
| baseline → final | replace-batch-1 | hylix | ashroot | 32 | +0 |
| baseline → final | replace-batch-16 | hylix | ashroot | 32 | +0 |
| baseline → final | replace-batch-100 | hylix | ashroot | 32 | +0 |
| baseline → final | replace-batch-failure-0 | hylix | ashroot | 32 | +0 |
| baseline → final | replace-batch-failure-7 | hylix | ashroot | 32 | +0 |
| baseline → final | replace-batch-failure-15 | hylix | ashroot | 32 | +0 |
| baseline → final | replace-batch-suffix | hylix | ashroot | 32 | +0 |
| baseline → final | upsert-batch-0 | hylix | ashroot | 32 | +0 |
| baseline → final | upsert-batch-1 | hylix | ashroot | 32 | +0 |
| baseline → final | upsert-batch-16 | hylix | ashroot | 32 | +0 |
| baseline → final | upsert-batch-100 | hylix | ashroot | 32 | +0 |
| baseline → final | upsert-batch-failure-0 | hylix | ashroot | 32 | +0 |
| baseline → final | upsert-batch-failure-7 | hylix | ashroot | 32 | +0 |
| baseline → final | upsert-batch-failure-15 | hylix | ashroot | 32 | +0 |
| baseline → final | upsert-batch-suffix | hylix | ashroot | 32 | +0 |
| baseline → final | atomic-success | hylix | ashroot | 32 | +0 |
| baseline → final | atomic-late-refusal | hylix | ashroot | 32 | +0 |
| baseline → final | atomic-explicit-trap | hylix | ashroot | 32 | +0 |
| baseline → final | atomic-factory-trap | hylix | ashroot | 32 | +0 |
| baseline → final | remove-existing | hylix | ashroot | 32 | -10,967 |
| baseline → final | remove-existing | hylix | ashroot | 1024 | -11,946 |
| baseline → final | remove-missing | hylix | ashroot | 32 | -112 |
| baseline → final | remove-effects-existing | hylix | ashroot | 32 | -10,967 |
| baseline → final | remove-effects-existing | hylix | ashroot | 1024 | -11,946 |
| baseline → final | remove-effects-missing | hylix | ashroot | 32 | -112 |
| baseline → final | remove-many-two | hylix | ashroot | 32 | -4 |
| baseline → final | remove-many-duplicates | hylix | ashroot | 32 | -4 |
| baseline → final | remove-many-missing | hylix | ashroot | 32 | +0 |
| baseline → final | clear-table | hylix | ashroot | 32 | -1,337,140 |
| baseline → final | clear-table | hylix | ashroot | 1024 | -113,785,586 |
| baseline → final | clear-table-empty | hylix | ashroot | 32 | -6,726 |
| baseline → final | clear-table-zero-rows | hylix | ashroot | 32 | -54 |
| baseline → final | clear-table-zero-edges | hylix | ashroot | 32 | -53,430 |
| baseline → final | clear-table-zero-bytes | hylix | ashroot | 32 | -54 |
| baseline → final | clear-table-bound-rows | hylix | ashroot | 32 | -54 |
| baseline → final | clear-table-bound-bytes | hylix | ashroot | 32 | -54 |
| baseline → final | clear-all | hylix | ashroot | 32 | +504 |
| baseline → final | clear-all | hylix | ashroot | 1024 | +504 |
| baseline → final | clear-all-empty | hylix | ashroot | 32 | +504 |
| baseline → final | clear-all-zero-rows | hylix | ashroot | 32 | +0 |
| baseline → final | clear-all-zero-bytes | hylix | ashroot | 32 | +0 |
| baseline → final | clear-all-bound-rows | hylix | ashroot | 32 | +0 |
| baseline → final | clear-all-bound-bytes | hylix | ashroot | 32 | +0 |
| baseline → final | relationship-cascade | hylix | ashroot | 32 | +0 |
| baseline → final | relationship-restrict | hylix | ashroot | 32 | +0 |
| baseline → final | relationship-null | hylix | ashroot | 32 | +0 |
| baseline → final | relationship-null-conflict | hylix | ashroot | 32 | +0 |
| baseline → final | relationship-null-grouped | hylix | ashroot | 32 | +0 |
| baseline → final | relationship-null-alias | hylix | ashroot | 32 | +0 |
| baseline → final | relationship-cascade-bound-rows | hylix | ashroot | 32 | +0 |
| baseline → final | relationship-cascade-bound-edges | hylix | ashroot | 32 | +0 |
| baseline → final | relationship-cascade-bound-bytes | hylix | ashroot | 32 | +0 |
| baseline → final | relationship-cycle-diamond | hylix | ashroot | 32 | +0 |
| baseline → final | bind-full-world | hylix | ashroot | 32 | +0 |
| baseline → final | create-attach-bind | hylix | ashroot | 32 | +0 |
| baseline → final | planner-empty | hylix | ashroot | 32 | +0 |
| baseline → final | planner-cascade | hylix | ashroot | 32 | +0 |
| baseline → final | planner-restrict | hylix | ashroot | 32 | +0 |
| baseline → final | planner-null | hylix | ashroot | 32 | +0 |
| baseline → final | plan-accessors-empty | hylix | ashroot | 32 | +0 |
| baseline → final | plan-accessors-cascade | hylix | ashroot | 32 | +0 |
| baseline → final | plan-accessors-restrict | hylix | ashroot | 32 | +0 |
| baseline → final | plan-accessors-null | hylix | ashroot | 32 | +0 |
| baseline → final | text-empty | hylix | ashroot | 32 | +0 |
| baseline → final | text-valid | hylix | ashroot | 32 | +0 |
| baseline → final | text-utf8-full | hylix | ashroot | 32 | +0 |
| baseline → final | text-overlength | hylix | ashroot | 32 | +0 |
| baseline → final | key-codec | hylix | ashroot | 32 | +0 |
| baseline → final | owning-projected | hylix | ashroot | 32 | +0 |
| baseline → final | owning-body | hylix | ashroot | 32 | +0 |
| baseline → final | owning-contains | hylix | ashroot | 32 | +0 |
| baseline → final | owning-replace | hylix | ashroot | 32 | +0 |
| baseline → final | component-primary-empty | hylix | ashroot | 32 | +0 |
| baseline → final | component-primary | hylix | ashroot | 32 | +0 |
| baseline → final | component-primary | hylix | ashroot | 1024 | +0 |
| baseline → final | component-composed-five-empty | hylix | ashroot | 32 | +0 |
| baseline → final | component-composed-five | hylix | ashroot | 32 | +0 |
| baseline → final | component-composed-five | hylix | ashroot | 1024 | +0 |
| baseline → final | component-validation | hylix | ashroot | 32 | +0 |
| baseline → final | component-projections | hylix | ashroot | 32 | +0 |
| baseline → final | component-index-0-empty | hylix | ashroot | 32 | +0 |
| baseline → final | component-index-0 | hylix | ashroot | 32 | +0 |
| baseline → final | component-index-0 | hylix | ashroot | 1024 | +0 |
| baseline → final | component-index-1-empty | hylix | ashroot | 32 | +0 |
| baseline → final | component-index-1 | hylix | ashroot | 32 | +0 |
| baseline → final | component-index-1 | hylix | ashroot | 1024 | +0 |
| baseline → final | component-index-2-empty | hylix | ashroot | 32 | +0 |
| baseline → final | component-index-2 | hylix | ashroot | 32 | +0 |
| baseline → final | component-index-2 | hylix | ashroot | 1024 | +0 |
| baseline → final | component-index-3-empty | hylix | ashroot | 32 | +0 |
| baseline → final | component-index-3 | hylix | ashroot | 32 | +0 |
| baseline → final | component-index-3 | hylix | ashroot | 1024 | +0 |
| baseline → final | component-unique-map | hylix | ashroot | 32 | +0 |
| baseline → final | component-unique-set | hylix | ashroot | 32 | +0 |
| baseline → final | component-sorted-build | hylix | ashroot | 32 | +0 |
| baseline → final | migration-12 | hylix | ashroot | 32 | -2,568 |
| baseline → final | migration-20 | hylix | ashroot | 32 | +248 |
| baseline → final | migration-20 | hylix | ashroot | 1024 | +248 |
| baseline → final | migration-21 | hylix | ashroot | 32 | +248 |
| baseline → final | migration-21 | hylix | ashroot | 1024 | +248 |
| baseline → final | migration-22 | hylix | ashroot | 32 | -9,160 |
| baseline → final | migration-22 | hylix | ashroot | 1024 | -300,808 |
| baseline → final | migration-23 | hylix | ashroot | 32 | +248 |
| baseline → final | migration-24 | hylix | ashroot | 32 | +248 |
| baseline → final | migration-24 | hylix | ashroot | 1024 | +248 |
| baseline → final | migration-26 | hylix | ashroot | 32 | +248 |
| baseline → final | migration-bad-final-parent | hylix | ashroot | 32 | +248 |
| baseline → final | migration-bad-final-parent | hylix | ashroot | 1024 | +248 |
| baseline → final | migration-late-trap | hylix | ashroot | 32 | +248 |
| baseline → final | migration-late-trap | hylix | ashroot | 1024 | +248 |
| baseline → final | migration-mapper-refusal | hylix | ashroot | 32 | +248 |
| baseline → final | migration-mapper-refusal | hylix | ashroot | 1024 | +248 |
| baseline → final | remove-missing-tiny-byte-budget | hylix | ashroot | 32 | -175 |
| baseline → final | remove-present-tiny-byte-budget | hylix | ashroot | 32 | -285 |
| baseline → final | remove-effects-missing-tiny-byte-budget | hylix | ashroot | 32 | -175 |
| baseline → final | remove-effects-present-tiny-byte-budget | hylix | ashroot | 32 | -285 |
| baseline → final | frame-hit | minima | ashroot | 32 | +0 |
| baseline → final | frame-hit | minima | ashroot | 1024 | +0 |
| baseline → final | read-empty-hit | minima | ashroot | 32 | +0 |
| baseline → final | read-empty-hit | minima | ashroot | 1024 | +0 |
| baseline → final | db-with-row-hit | minima | ashroot | 32 | +0 |
| baseline → final | db-with-row-hit | minima | ashroot | 1024 | +0 |
| baseline → final | db-with-row-miss | minima | ashroot | 32 | +0 |
| baseline → final | table-with-row-hit | minima | ashroot | 32 | +0 |
| baseline → final | table-with-row-hit | minima | ashroot | 1024 | +0 |
| baseline → final | table-with-row-miss | minima | ashroot | 32 | +0 |
| baseline → final | db-contains-hit | minima | ashroot | 32 | +107 |
| baseline → final | db-contains-hit | minima | ashroot | 1024 | +107 |
| baseline → final | db-contains-miss | minima | ashroot | 32 | +0 |
| baseline → final | table-contains-hit | minima | ashroot | 32 | +107 |
| baseline → final | table-contains-hit | minima | ashroot | 1024 | +107 |
| baseline → final | table-contains-miss | minima | ashroot | 32 | +0 |
| baseline → final | length-nonempty | minima | ashroot | 32 | +0 |
| baseline → final | length-nonempty | minima | ashroot | 1024 | +0 |
| baseline → final | length-zero | minima | ashroot | 32 | +0 |
| baseline → final | empty-nonempty | minima | ashroot | 32 | +0 |
| baseline → final | empty-nonempty | minima | ashroot | 1024 | +0 |
| baseline → final | empty-zero | minima | ashroot | 32 | +0 |
| baseline → final | scan-keys-all | minima | ashroot | 32 | +0 |
| baseline → final | scan-keys-all | minima | ashroot | 1024 | +0 |
| baseline → final | scan-keys-zero | minima | ashroot | 32 | +0 |
| baseline → final | scan-keys-bounded | minima | ashroot | 32 | +0 |
| baseline → final | scan-keys-after | minima | ashroot | 32 | +0 |
| baseline → final | scan-keys-reversed | minima | ashroot | 32 | +0 |
| baseline → final | scan-keys-empty | minima | ashroot | 32 | +0 |
| baseline → final | scan-keys-bad-kind | minima | ashroot | 32 | +0 |
| baseline → final | rows-all | minima | ashroot | 32 | +0 |
| baseline → final | rows-all | minima | ashroot | 1024 | +0 |
| baseline → final | rows-prefix | minima | ashroot | 32 | +0 |
| baseline → final | rows-zero | minima | ashroot | 32 | +0 |
| baseline → final | rows-filter | minima | ashroot | 32 | +0 |
| baseline → final | rows-mapper-first | minima | ashroot | 32 | +0 |
| baseline → final | rows-mapper-third | minima | ashroot | 32 | +0 |
| baseline → final | rows-empty | minima | ashroot | 32 | +0 |
| baseline → final | rows-bounded | minima | ashroot | 32 | +0 |
| baseline → final | visit-all | minima | ashroot | 32 | +0 |
| baseline → final | visit-all | minima | ashroot | 1024 | +0 |
| baseline → final | visit-prefix | minima | ashroot | 32 | +0 |
| baseline → final | visit-zero | minima | ashroot | 32 | +0 |
| baseline → final | visit-filter | minima | ashroot | 32 | +0 |
| baseline → final | visit-mapper-first | minima | ashroot | 32 | +0 |
| baseline → final | visit-mapper-third | minima | ashroot | 32 | +0 |
| baseline → final | visit-empty | minima | ashroot | 32 | +0 |
| baseline → final | visit-bounded | minima | ashroot | 32 | +0 |
| baseline → final | lookup-ordered | minima | ashroot | 32 | +0 |
| baseline → final | lookup-prefix | minima | ashroot | 32 | +0 |
| baseline → final | lookup-take | minima | ashroot | 32 | +0 |
| baseline → final | lookup-zero | minima | ashroot | 32 | +0 |
| baseline → final | lookup-filter | minima | ashroot | 32 | +0 |
| baseline → final | lookup-error | minima | ashroot | 32 | +0 |
| baseline → final | rows-hint-initial | minima | ashroot | 32 | +0 |
| baseline → final | rows-hint-partial | minima | ashroot | 32 | +0 |
| baseline → final | rows-hint-filter | minima | ashroot | 32 | +0 |
| baseline → final | rows-hint-exhausted | minima | ashroot | 32 | +0 |
| baseline → final | lookup-hint-initial | minima | ashroot | 32 | +0 |
| baseline → final | lookup-hint-partial | minima | ashroot | 32 | +0 |
| baseline → final | lookup-hint-filter | minima | ashroot | 32 | +0 |
| baseline → final | lookup-hint-exhausted | minima | ashroot | 32 | +0 |
| baseline → final | entries-hint-initial | minima | ashroot | 32 | +0 |
| baseline → final | entries-hint-partial | minima | ashroot | 32 | +0 |
| baseline → final | entries-hint-filter | minima | ashroot | 32 | +0 |
| baseline → final | entries-hint-exhausted | minima | ashroot | 32 | +0 |
| baseline → final | index-view | minima | ashroot | 32 | +0 |
| baseline → final | query-view | minima | ashroot | 32 | +0 |
| baseline → final | custom-query | minima | ashroot | 32 | +0 |
| baseline → final | index-length | minima | ashroot | 32 | +0 |
| baseline → final | index-length | minima | ashroot | 1024 | +0 |
| baseline → final | index-length-zero | minima | ashroot | 32 | +0 |
| baseline → final | index-empty | minima | ashroot | 32 | +0 |
| baseline → final | index-empty | minima | ashroot | 1024 | +0 |
| baseline → final | index-empty-zero | minima | ashroot | 32 | +0 |
| baseline → final | index-first-hit | minima | ashroot | 32 | +0 |
| baseline → final | index-first-miss | minima | ashroot | 32 | +0 |
| baseline → final | index-first-name | minima | ashroot | 32 | +0 |
| baseline → final | index-scan-score | minima | ashroot | 32 | +0 |
| baseline → final | index-scan-score | minima | ashroot | 1024 | +0 |
| baseline → final | index-scan-zero | minima | ashroot | 32 | +0 |
| baseline → final | index-scan-country-after | minima | ashroot | 32 | +0 |
| baseline → final | index-scan-text | minima | ashroot | 32 | +0 |
| baseline → final | index-scan-bounds | minima | ashroot | 32 | +0 |
| baseline → final | index-scan-empty | minima | ashroot | 32 | +0 |
| baseline → final | entries-score | minima | ashroot | 32 | +0 |
| baseline → final | entries-score | minima | ashroot | 1024 | +0 |
| baseline → final | entries-zero | minima | ashroot | 32 | +0 |
| baseline → final | entries-country-after | minima | ashroot | 32 | +0 |
| baseline → final | entries-text | minima | ashroot | 32 | +0 |
| baseline → final | entries-bounds | minima | ashroot | 32 | +0 |
| baseline → final | entries-empty | minima | ashroot | 32 | +0 |
| baseline → final | index-rows-score | minima | ashroot | 32 | +0 |
| baseline → final | index-rows-score | minima | ashroot | 1024 | +0 |
| baseline → final | index-rows-zero | minima | ashroot | 32 | +0 |
| baseline → final | index-rows-country-after | minima | ashroot | 32 | +0 |
| baseline → final | index-rows-text | minima | ashroot | 32 | +0 |
| baseline → final | index-rows-bounds | minima | ashroot | 32 | +0 |
| baseline → final | index-rows-empty | minima | ashroot | 32 | +0 |
| baseline → final | descending-tie-order | minima | ashroot | 32 | +0 |
| baseline → final | composite-range | minima | ashroot | 32 | +0 |
| baseline → final | insert-table-0 | minima | ashroot | 32 | -1,399 |
| baseline → final | insert-table-0 | minima | ashroot | 1024 | -2,151 |
| baseline → final | insert-table-1 | minima | ashroot | 32 | -1,394 |
| baseline → final | insert-table-2 | minima | ashroot | 32 | -1,430 |
| baseline → final | insert-table-2 | minima | ashroot | 1024 | -2,182 |
| baseline → final | insert-table-3 | minima | ashroot | 32 | -1,780 |
| baseline → final | insert-table-4 | minima | ashroot | 32 | -1,386 |
| baseline → final | insert-table-10 | minima | ashroot | 32 | -1,386 |
| baseline → final | insert-table-11 | minima | ashroot | 32 | -1,405 |
| baseline → final | insert-four-minimum | minima | ashroot | 32 | -1,430 |
| baseline → final | insert-duplicate | minima | ashroot | 32 | -777 |
| baseline → final | insert-invalid-age | minima | ashroot | 32 | +17 |
| baseline → final | insert-long-name | minima | ashroot | 32 | +0 |
| baseline → final | insert-unique | minima | ashroot | 32 | -20 |
| baseline → final | insert-sparse-absent | minima | ashroot | 32 | -1,386 |
| baseline → final | insert-missing-parent | minima | ashroot | 32 | -5 |
| baseline → final | insert-bad-canonical-null | minima | ashroot | 32 | -15 |
| baseline → final | insert-self-reference | minima | ashroot | 32 | +0 |
| baseline → final | replace-same | minima | ashroot | 32 | -239 |
| baseline → final | replace-score-only | minima | ashroot | 32 | -239 |
| baseline → final | replace-score-only | minima | ashroot | 1024 | -347 |
| baseline → final | replace-all-indexes | minima | ashroot | 32 | -239 |
| baseline → final | replace-missing | minima | ashroot | 32 | -1 |
| baseline → final | replace-invalid | minima | ashroot | 32 | +136 |
| baseline → final | upsert-same | minima | ashroot | 32 | -253 |
| baseline → final | upsert-score-only | minima | ashroot | 32 | -253 |
| baseline → final | upsert-score-only | minima | ashroot | 1024 | -369 |
| baseline → final | upsert-all-indexes | minima | ashroot | 32 | -253 |
| baseline → final | upsert-missing | minima | ashroot | 32 | -1,439 |
| baseline → final | upsert-invalid | minima | ashroot | 32 | +115 |
| baseline → final | update-same | minima | ashroot | 32 | -270 |
| baseline → final | update-score-only | minima | ashroot | 32 | -270 |
| baseline → final | update-score-only | minima | ashroot | 1024 | -386 |
| baseline → final | update-all-indexes | minima | ashroot | 32 | -270 |
| baseline → final | update-missing | minima | ashroot | 32 | -14 |
| baseline → final | update-invalid | minima | ashroot | 32 | +132 |
| baseline → final | update-factory-refusal | minima | ashroot | 32 | +134 |
| baseline → final | replace-unique-refusal | minima | ashroot | 32 | +73 |
| baseline → final | replace-sparse-absence | minima | ashroot | 32 | -177 |
| baseline → final | replace-sparse-presence | minima | ashroot | 32 | -238 |
| baseline → final | insert-batch-0 | minima | ashroot | 32 | +0 |
| baseline → final | insert-batch-1 | minima | ashroot | 32 | -1,433 |
| baseline → final | insert-batch-16 | minima | ashroot | 32 | -20,402 |
| baseline → final | insert-batch-100 | minima | ashroot | 32 | -155,998 |
| baseline → final | insert-batch-failure-0 | minima | ashroot | 32 | -827 |
| baseline → final | insert-batch-failure-7 | minima | ashroot | 32 | -9,407 |
| baseline → final | insert-batch-failure-15 | minima | ashroot | 32 | -20,027 |
| baseline → final | insert-batch-suffix | minima | ashroot | 32 | -8,621 |
| baseline → final | replace-batch-0 | minima | ashroot | 32 | +0 |
| baseline → final | replace-batch-1 | minima | ashroot | 32 | -240 |
| baseline → final | replace-batch-16 | minima | ashroot | 32 | -4,663 |
| baseline → final | replace-batch-100 | minima | ashroot | 32 | -36,141 |
| baseline → final | replace-batch-failure-0 | minima | ashroot | 32 | +4 |
| baseline → final | replace-batch-failure-7 | minima | ashroot | 32 | -1,935 |
| baseline → final | replace-batch-failure-15 | minima | ashroot | 32 | -4,357 |
| baseline → final | replace-batch-suffix | minima | ashroot | 32 | -1,931 |
| baseline → final | upsert-batch-0 | minima | ashroot | 32 | +0 |
| baseline → final | upsert-batch-1 | minima | ashroot | 32 | -1,433 |
| baseline → final | upsert-batch-16 | minima | ashroot | 32 | -20,402 |
| baseline → final | upsert-batch-100 | minima | ashroot | 32 | -155,998 |
| baseline → final | upsert-batch-failure-0 | minima | ashroot | 32 | +115 |
| baseline → final | upsert-batch-failure-7 | minima | ashroot | 32 | -1,775 |
| baseline → final | upsert-batch-failure-15 | minima | ashroot | 32 | -4,197 |
| baseline → final | upsert-batch-suffix | minima | ashroot | 32 | -8,621 |
| baseline → final | atomic-success | minima | ashroot | 32 | -2,490 |
| baseline → final | atomic-late-refusal | minima | ashroot | 32 | -2,207 |
| baseline → final | atomic-explicit-trap | minima | ashroot | 32 | -2,490 |
| baseline → final | atomic-factory-trap | minima | ashroot | 32 | -1,430 |
| baseline → final | remove-existing | minima | ashroot | 32 | -9,599 |
| baseline → final | remove-existing | minima | ashroot | 1024 | -9,959 |
| baseline → final | remove-missing | minima | ashroot | 32 | -197 |
| baseline → final | remove-effects-existing | minima | ashroot | 32 | -9,599 |
| baseline → final | remove-effects-existing | minima | ashroot | 1024 | -9,959 |
| baseline → final | remove-effects-missing | minima | ashroot | 32 | -197 |
| baseline → final | remove-many-two | minima | ashroot | 32 | +1,634 |
| baseline → final | remove-many-duplicates | minima | ashroot | 32 | +1,634 |
| baseline → final | remove-many-missing | minima | ashroot | 32 | +107 |
| baseline → final | clear-table | minima | ashroot | 32 | -525,527 |
| baseline → final | clear-table | minima | ashroot | 1024 | -16,792,250 |
| baseline → final | clear-table-empty | minima | ashroot | 32 | -5,144 |
| baseline → final | clear-table-zero-rows | minima | ashroot | 32 | -51 |
| baseline → final | clear-table-zero-edges | minima | ashroot | 32 | -84,282 |
| baseline → final | clear-table-zero-bytes | minima | ashroot | 32 | -51 |
| baseline → final | clear-table-bound-rows | minima | ashroot | 32 | -51 |
| baseline → final | clear-table-bound-bytes | minima | ashroot | 32 | -51 |
| baseline → final | clear-all | minima | ashroot | 32 | +940 |
| baseline → final | clear-all | minima | ashroot | 1024 | +940 |
| baseline → final | clear-all-empty | minima | ashroot | 32 | +940 |
| baseline → final | clear-all-zero-rows | minima | ashroot | 32 | +0 |
| baseline → final | clear-all-zero-bytes | minima | ashroot | 32 | +0 |
| baseline → final | clear-all-bound-rows | minima | ashroot | 32 | +425 |
| baseline → final | clear-all-bound-bytes | minima | ashroot | 32 | +425 |
| baseline → final | relationship-cascade | minima | ashroot | 32 | +1,654 |
| baseline → final | relationship-restrict | minima | ashroot | 32 | +214 |
| baseline → final | relationship-null | minima | ashroot | 32 | +934 |
| baseline → final | relationship-null-conflict | minima | ashroot | 32 | +214 |
| baseline → final | relationship-null-grouped | minima | ashroot | 32 | +1,761 |
| baseline → final | relationship-null-alias | minima | ashroot | 32 | +934 |
| baseline → final | relationship-cascade-bound-rows | minima | ashroot | 32 | +214 |
| baseline → final | relationship-cascade-bound-edges | minima | ashroot | 32 | +214 |
| baseline → final | relationship-cascade-bound-bytes | minima | ashroot | 32 | +107 |
| baseline → final | relationship-cycle-diamond | minima | ashroot | 32 | +2,479 |
| baseline → final | bind-full-world | minima | ashroot | 32 | +0 |
| baseline → final | create-attach-bind | minima | ashroot | 32 | +0 |
| baseline → final | minima-root | minima | ashroot | 32 | +0 |
| baseline → final | minima-resource-construction | minima | ashroot | 32 | +0 |
| baseline → final | planner-empty | minima | ashroot | 32 | +0 |
| baseline → final | planner-cascade | minima | ashroot | 32 | +0 |
| baseline → final | planner-restrict | minima | ashroot | 32 | +0 |
| baseline → final | planner-null | minima | ashroot | 32 | +0 |
| baseline → final | plan-accessors-empty | minima | ashroot | 32 | +0 |
| baseline → final | plan-accessors-cascade | minima | ashroot | 32 | +0 |
| baseline → final | plan-accessors-restrict | minima | ashroot | 32 | +0 |
| baseline → final | plan-accessors-null | minima | ashroot | 32 | +0 |
| baseline → final | text-empty | minima | ashroot | 32 | +0 |
| baseline → final | text-valid | minima | ashroot | 32 | +0 |
| baseline → final | text-utf8-full | minima | ashroot | 32 | +0 |
| baseline → final | text-overlength | minima | ashroot | 32 | +0 |
| baseline → final | key-codec | minima | ashroot | 32 | +0 |
| baseline → final | component-primary-empty | minima | ashroot | 32 | +0 |
| baseline → final | component-primary | minima | ashroot | 32 | +0 |
| baseline → final | component-primary | minima | ashroot | 1024 | +0 |
| baseline → final | component-composed-five-empty | minima | ashroot | 32 | +0 |
| baseline → final | component-composed-five | minima | ashroot | 32 | +0 |
| baseline → final | component-composed-five | minima | ashroot | 1024 | +0 |
| baseline → final | component-validation | minima | ashroot | 32 | +0 |
| baseline → final | component-projections | minima | ashroot | 32 | +0 |
| baseline → final | component-index-0-empty | minima | ashroot | 32 | +0 |
| baseline → final | component-index-0 | minima | ashroot | 32 | +0 |
| baseline → final | component-index-0 | minima | ashroot | 1024 | +0 |
| baseline → final | component-index-1-empty | minima | ashroot | 32 | +0 |
| baseline → final | component-index-1 | minima | ashroot | 32 | +0 |
| baseline → final | component-index-1 | minima | ashroot | 1024 | +0 |
| baseline → final | component-index-2-empty | minima | ashroot | 32 | +0 |
| baseline → final | component-index-2 | minima | ashroot | 32 | +0 |
| baseline → final | component-index-2 | minima | ashroot | 1024 | +0 |
| baseline → final | component-index-3-empty | minima | ashroot | 32 | +0 |
| baseline → final | component-index-3 | minima | ashroot | 32 | +0 |
| baseline → final | component-index-3 | minima | ashroot | 1024 | +0 |
| baseline → final | component-unique-map | minima | ashroot | 32 | +0 |
| baseline → final | component-unique-set | minima | ashroot | 32 | +0 |
| baseline → final | component-sorted-build | minima | ashroot | 32 | +0 |
| baseline → final | component-grouped-read | minima | ashroot | 32 | +0 |
| baseline → final | migration-20 | minima | ashroot | 32 | +544 |
| baseline → final | migration-20 | minima | ashroot | 1024 | +544 |
| baseline → final | migration-21 | minima | ashroot | 32 | +2,592 |
| baseline → final | migration-21 | minima | ashroot | 1024 | +66,080 |
| baseline → final | migration-22 | minima | ashroot | 32 | +2,592 |
| baseline → final | migration-22 | minima | ashroot | 1024 | +66,080 |
| baseline → final | migration-23 | minima | ashroot | 32 | +544 |
| baseline → final | migration-24 | minima | ashroot | 32 | +3,968 |
| baseline → final | migration-24 | minima | ashroot | 1024 | +110,112 |
| baseline → final | migration-26 | minima | ashroot | 32 | +544 |
| baseline → final | migration-bad-final-parent | minima | ashroot | 32 | +544 |
| baseline → final | migration-bad-final-parent | minima | ashroot | 1024 | +544 |
| baseline → final | migration-late-trap | minima | ashroot | 32 | +2,592 |
| baseline → final | migration-late-trap | minima | ashroot | 1024 | +66,080 |
| baseline → final | migration-mapper-refusal | minima | ashroot | 32 | +544 |
| baseline → final | migration-mapper-refusal | minima | ashroot | 1024 | +544 |
| baseline → final | remove-missing-tiny-byte-budget | minima | ashroot | 32 | -174 |
| baseline → final | remove-present-tiny-byte-budget | minima | ashroot | 32 | -177 |
| baseline → final | remove-effects-missing-tiny-byte-budget | minima | ashroot | 32 | -174 |
| baseline → final | remove-effects-present-tiny-byte-budget | minima | ashroot | 32 | -177 |
| baseline → final | frame-hit | nyxus | reference | 32 | +0 |
| baseline → final | frame-hit | nyxus | reference | 1024 | +0 |
| baseline → final | read-empty-hit | nyxus | reference | 32 | +0 |
| baseline → final | read-empty-hit | nyxus | reference | 1024 | +0 |
| baseline → final | db-with-row-hit | nyxus | reference | 32 | +0 |
| baseline → final | db-with-row-hit | nyxus | reference | 1024 | +0 |
| baseline → final | db-with-row-miss | nyxus | reference | 32 | +0 |
| baseline → final | table-with-row-hit | nyxus | reference | 32 | +0 |
| baseline → final | table-with-row-hit | nyxus | reference | 1024 | +0 |
| baseline → final | table-with-row-miss | nyxus | reference | 32 | +0 |
| baseline → final | db-contains-hit | nyxus | reference | 32 | +0 |
| baseline → final | db-contains-hit | nyxus | reference | 1024 | +0 |
| baseline → final | db-contains-miss | nyxus | reference | 32 | +0 |
| baseline → final | table-contains-hit | nyxus | reference | 32 | +0 |
| baseline → final | table-contains-hit | nyxus | reference | 1024 | +0 |
| baseline → final | table-contains-miss | nyxus | reference | 32 | +0 |
| baseline → final | length-nonempty | nyxus | reference | 32 | +0 |
| baseline → final | length-nonempty | nyxus | reference | 1024 | +0 |
| baseline → final | length-zero | nyxus | reference | 32 | +0 |
| baseline → final | empty-nonempty | nyxus | reference | 32 | +0 |
| baseline → final | empty-nonempty | nyxus | reference | 1024 | +0 |
| baseline → final | empty-zero | nyxus | reference | 32 | +0 |
| baseline → final | scan-keys-all | nyxus | reference | 32 | +0 |
| baseline → final | scan-keys-all | nyxus | reference | 1024 | +0 |
| baseline → final | scan-keys-zero | nyxus | reference | 32 | +0 |
| baseline → final | scan-keys-bounded | nyxus | reference | 32 | +0 |
| baseline → final | scan-keys-after | nyxus | reference | 32 | +0 |
| baseline → final | scan-keys-reversed | nyxus | reference | 32 | +0 |
| baseline → final | scan-keys-empty | nyxus | reference | 32 | +0 |
| baseline → final | scan-keys-bad-kind | nyxus | reference | 32 | +0 |
| baseline → final | rows-all | nyxus | reference | 32 | +0 |
| baseline → final | rows-all | nyxus | reference | 1024 | +0 |
| baseline → final | rows-prefix | nyxus | reference | 32 | +0 |
| baseline → final | rows-zero | nyxus | reference | 32 | +0 |
| baseline → final | rows-filter | nyxus | reference | 32 | +0 |
| baseline → final | rows-mapper-first | nyxus | reference | 32 | +0 |
| baseline → final | rows-mapper-third | nyxus | reference | 32 | +0 |
| baseline → final | rows-empty | nyxus | reference | 32 | +0 |
| baseline → final | rows-bounded | nyxus | reference | 32 | +0 |
| baseline → final | visit-all | nyxus | reference | 32 | +0 |
| baseline → final | visit-all | nyxus | reference | 1024 | +0 |
| baseline → final | visit-prefix | nyxus | reference | 32 | +0 |
| baseline → final | visit-zero | nyxus | reference | 32 | +0 |
| baseline → final | visit-filter | nyxus | reference | 32 | +0 |
| baseline → final | visit-mapper-first | nyxus | reference | 32 | +0 |
| baseline → final | visit-mapper-third | nyxus | reference | 32 | +0 |
| baseline → final | visit-empty | nyxus | reference | 32 | +0 |
| baseline → final | visit-bounded | nyxus | reference | 32 | +0 |
| baseline → final | lookup-ordered | nyxus | reference | 32 | +0 |
| baseline → final | lookup-prefix | nyxus | reference | 32 | +0 |
| baseline → final | lookup-take | nyxus | reference | 32 | +0 |
| baseline → final | lookup-zero | nyxus | reference | 32 | +0 |
| baseline → final | lookup-filter | nyxus | reference | 32 | +0 |
| baseline → final | lookup-error | nyxus | reference | 32 | +0 |
| baseline → final | rows-hint-initial | nyxus | reference | 32 | +0 |
| baseline → final | rows-hint-partial | nyxus | reference | 32 | +0 |
| baseline → final | rows-hint-filter | nyxus | reference | 32 | +0 |
| baseline → final | rows-hint-exhausted | nyxus | reference | 32 | +0 |
| baseline → final | lookup-hint-initial | nyxus | reference | 32 | +0 |
| baseline → final | lookup-hint-partial | nyxus | reference | 32 | +0 |
| baseline → final | lookup-hint-filter | nyxus | reference | 32 | +0 |
| baseline → final | lookup-hint-exhausted | nyxus | reference | 32 | +0 |
| baseline → final | entries-hint-initial | nyxus | reference | 32 | +0 |
| baseline → final | entries-hint-partial | nyxus | reference | 32 | +0 |
| baseline → final | entries-hint-filter | nyxus | reference | 32 | +0 |
| baseline → final | entries-hint-exhausted | nyxus | reference | 32 | +0 |
| baseline → final | index-view | nyxus | reference | 32 | +0 |
| baseline → final | query-view | nyxus | reference | 32 | +0 |
| baseline → final | custom-query | nyxus | reference | 32 | +0 |
| baseline → final | index-length | nyxus | reference | 32 | +0 |
| baseline → final | index-length | nyxus | reference | 1024 | +0 |
| baseline → final | index-length-zero | nyxus | reference | 32 | +0 |
| baseline → final | index-empty | nyxus | reference | 32 | +0 |
| baseline → final | index-empty | nyxus | reference | 1024 | +0 |
| baseline → final | index-empty-zero | nyxus | reference | 32 | +0 |
| baseline → final | index-first-hit | nyxus | reference | 32 | +0 |
| baseline → final | index-first-miss | nyxus | reference | 32 | +0 |
| baseline → final | index-first-name | nyxus | reference | 32 | +0 |
| baseline → final | index-scan-score | nyxus | reference | 32 | +0 |
| baseline → final | index-scan-score | nyxus | reference | 1024 | +0 |
| baseline → final | index-scan-zero | nyxus | reference | 32 | +0 |
| baseline → final | index-scan-country-after | nyxus | reference | 32 | +0 |
| baseline → final | index-scan-text | nyxus | reference | 32 | +0 |
| baseline → final | index-scan-bounds | nyxus | reference | 32 | +0 |
| baseline → final | index-scan-empty | nyxus | reference | 32 | +0 |
| baseline → final | entries-score | nyxus | reference | 32 | +0 |
| baseline → final | entries-score | nyxus | reference | 1024 | +0 |
| baseline → final | entries-zero | nyxus | reference | 32 | +0 |
| baseline → final | entries-country-after | nyxus | reference | 32 | +0 |
| baseline → final | entries-text | nyxus | reference | 32 | +0 |
| baseline → final | entries-bounds | nyxus | reference | 32 | +0 |
| baseline → final | entries-empty | nyxus | reference | 32 | +0 |
| baseline → final | index-rows-score | nyxus | reference | 32 | +0 |
| baseline → final | index-rows-score | nyxus | reference | 1024 | +0 |
| baseline → final | index-rows-zero | nyxus | reference | 32 | +0 |
| baseline → final | index-rows-country-after | nyxus | reference | 32 | +0 |
| baseline → final | index-rows-text | nyxus | reference | 32 | +0 |
| baseline → final | index-rows-bounds | nyxus | reference | 32 | +0 |
| baseline → final | index-rows-empty | nyxus | reference | 32 | +0 |
| baseline → final | descending-tie-order | nyxus | reference | 32 | +0 |
| baseline → final | composite-range | nyxus | reference | 32 | +0 |
| baseline → final | insert-table-0 | nyxus | reference | 32 | +0 |
| baseline → final | insert-table-0 | nyxus | reference | 1024 | +0 |
| baseline → final | insert-table-1 | nyxus | reference | 32 | +0 |
| baseline → final | insert-table-2 | nyxus | reference | 32 | +0 |
| baseline → final | insert-table-2 | nyxus | reference | 1024 | +0 |
| baseline → final | insert-table-3 | nyxus | reference | 32 | +0 |
| baseline → final | insert-table-4 | nyxus | reference | 32 | +0 |
| baseline → final | insert-table-10 | nyxus | reference | 32 | +0 |
| baseline → final | insert-table-11 | nyxus | reference | 32 | +0 |
| baseline → final | insert-four-minimum | nyxus | reference | 32 | +0 |
| baseline → final | insert-duplicate | nyxus | reference | 32 | +0 |
| baseline → final | insert-invalid-age | nyxus | reference | 32 | +0 |
| baseline → final | insert-long-name | nyxus | reference | 32 | +0 |
| baseline → final | insert-unique | nyxus | reference | 32 | +0 |
| baseline → final | insert-sparse-absent | nyxus | reference | 32 | +0 |
| baseline → final | insert-missing-parent | nyxus | reference | 32 | +0 |
| baseline → final | insert-bad-canonical-null | nyxus | reference | 32 | +0 |
| baseline → final | insert-self-reference | nyxus | reference | 32 | +0 |
| baseline → final | replace-same | nyxus | reference | 32 | +0 |
| baseline → final | replace-score-only | nyxus | reference | 32 | +0 |
| baseline → final | replace-score-only | nyxus | reference | 1024 | +0 |
| baseline → final | replace-all-indexes | nyxus | reference | 32 | +0 |
| baseline → final | replace-missing | nyxus | reference | 32 | +0 |
| baseline → final | replace-invalid | nyxus | reference | 32 | +0 |
| baseline → final | upsert-same | nyxus | reference | 32 | +0 |
| baseline → final | upsert-score-only | nyxus | reference | 32 | +0 |
| baseline → final | upsert-score-only | nyxus | reference | 1024 | +0 |
| baseline → final | upsert-all-indexes | nyxus | reference | 32 | +0 |
| baseline → final | upsert-missing | nyxus | reference | 32 | +0 |
| baseline → final | upsert-invalid | nyxus | reference | 32 | +0 |
| baseline → final | update-same | nyxus | reference | 32 | +0 |
| baseline → final | update-score-only | nyxus | reference | 32 | +0 |
| baseline → final | update-score-only | nyxus | reference | 1024 | +0 |
| baseline → final | update-all-indexes | nyxus | reference | 32 | +0 |
| baseline → final | update-missing | nyxus | reference | 32 | +0 |
| baseline → final | update-invalid | nyxus | reference | 32 | +0 |
| baseline → final | update-factory-refusal | nyxus | reference | 32 | +0 |
| baseline → final | replace-unique-refusal | nyxus | reference | 32 | +0 |
| baseline → final | replace-sparse-absence | nyxus | reference | 32 | +0 |
| baseline → final | replace-sparse-presence | nyxus | reference | 32 | +0 |
| baseline → final | insert-batch-0 | nyxus | reference | 32 | +0 |
| baseline → final | insert-batch-1 | nyxus | reference | 32 | +0 |
| baseline → final | insert-batch-16 | nyxus | reference | 32 | +0 |
| baseline → final | insert-batch-100 | nyxus | reference | 32 | +0 |
| baseline → final | insert-batch-failure-0 | nyxus | reference | 32 | +0 |
| baseline → final | insert-batch-failure-7 | nyxus | reference | 32 | +0 |
| baseline → final | insert-batch-failure-15 | nyxus | reference | 32 | +0 |
| baseline → final | insert-batch-suffix | nyxus | reference | 32 | +0 |
| baseline → final | replace-batch-0 | nyxus | reference | 32 | +0 |
| baseline → final | replace-batch-1 | nyxus | reference | 32 | +0 |
| baseline → final | replace-batch-16 | nyxus | reference | 32 | +0 |
| baseline → final | replace-batch-100 | nyxus | reference | 32 | +0 |
| baseline → final | replace-batch-failure-0 | nyxus | reference | 32 | +0 |
| baseline → final | replace-batch-failure-7 | nyxus | reference | 32 | +0 |
| baseline → final | replace-batch-failure-15 | nyxus | reference | 32 | +0 |
| baseline → final | replace-batch-suffix | nyxus | reference | 32 | +0 |
| baseline → final | upsert-batch-0 | nyxus | reference | 32 | +0 |
| baseline → final | upsert-batch-1 | nyxus | reference | 32 | +0 |
| baseline → final | upsert-batch-16 | nyxus | reference | 32 | +0 |
| baseline → final | upsert-batch-100 | nyxus | reference | 32 | +0 |
| baseline → final | upsert-batch-failure-0 | nyxus | reference | 32 | +0 |
| baseline → final | upsert-batch-failure-7 | nyxus | reference | 32 | +0 |
| baseline → final | upsert-batch-failure-15 | nyxus | reference | 32 | +0 |
| baseline → final | upsert-batch-suffix | nyxus | reference | 32 | +0 |
| baseline → final | atomic-success | nyxus | reference | 32 | +0 |
| baseline → final | atomic-late-refusal | nyxus | reference | 32 | +0 |
| baseline → final | atomic-explicit-trap | nyxus | reference | 32 | +0 |
| baseline → final | atomic-factory-trap | nyxus | reference | 32 | +0 |
| baseline → final | remove-existing | nyxus | reference | 32 | +0 |
| baseline → final | remove-existing | nyxus | reference | 1024 | +0 |
| baseline → final | remove-missing | nyxus | reference | 32 | +0 |
| baseline → final | remove-effects-existing | nyxus | reference | 32 | +0 |
| baseline → final | remove-effects-existing | nyxus | reference | 1024 | +0 |
| baseline → final | remove-effects-missing | nyxus | reference | 32 | +0 |
| baseline → final | remove-many-two | nyxus | reference | 32 | +0 |
| baseline → final | remove-many-duplicates | nyxus | reference | 32 | +0 |
| baseline → final | remove-many-missing | nyxus | reference | 32 | +0 |
| baseline → final | clear-table | nyxus | reference | 32 | +0 |
| baseline → final | clear-table | nyxus | reference | 1024 | +0 |
| baseline → final | clear-table-empty | nyxus | reference | 32 | +0 |
| baseline → final | clear-table-zero-rows | nyxus | reference | 32 | +0 |
| baseline → final | clear-table-zero-edges | nyxus | reference | 32 | +0 |
| baseline → final | clear-table-zero-bytes | nyxus | reference | 32 | +0 |
| baseline → final | clear-table-bound-rows | nyxus | reference | 32 | +0 |
| baseline → final | clear-table-bound-bytes | nyxus | reference | 32 | +0 |
| baseline → final | clear-all | nyxus | reference | 32 | +0 |
| baseline → final | clear-all | nyxus | reference | 1024 | +0 |
| baseline → final | clear-all-empty | nyxus | reference | 32 | +0 |
| baseline → final | clear-all-zero-rows | nyxus | reference | 32 | +0 |
| baseline → final | clear-all-zero-bytes | nyxus | reference | 32 | +0 |
| baseline → final | clear-all-bound-rows | nyxus | reference | 32 | +0 |
| baseline → final | clear-all-bound-bytes | nyxus | reference | 32 | +0 |
| baseline → final | relationship-cascade | nyxus | reference | 32 | +0 |
| baseline → final | relationship-restrict | nyxus | reference | 32 | +0 |
| baseline → final | relationship-null | nyxus | reference | 32 | +0 |
| baseline → final | relationship-null-conflict | nyxus | reference | 32 | +0 |
| baseline → final | relationship-null-grouped | nyxus | reference | 32 | +0 |
| baseline → final | relationship-null-alias | nyxus | reference | 32 | +0 |
| baseline → final | relationship-cascade-bound-rows | nyxus | reference | 32 | +0 |
| baseline → final | relationship-cascade-bound-edges | nyxus | reference | 32 | +0 |
| baseline → final | relationship-cascade-bound-bytes | nyxus | reference | 32 | +0 |
| baseline → final | relationship-cycle-diamond | nyxus | reference | 32 | +0 |
| baseline → final | bind-full-world | nyxus | reference | 32 | +0 |
| baseline → final | create-attach-bind | nyxus | reference | 32 | +0 |
| baseline → final | planner-empty | nyxus | reference | 32 | +0 |
| baseline → final | planner-cascade | nyxus | reference | 32 | +0 |
| baseline → final | planner-restrict | nyxus | reference | 32 | +0 |
| baseline → final | planner-null | nyxus | reference | 32 | +0 |
| baseline → final | plan-accessors-empty | nyxus | reference | 32 | +0 |
| baseline → final | plan-accessors-cascade | nyxus | reference | 32 | +0 |
| baseline → final | plan-accessors-restrict | nyxus | reference | 32 | +0 |
| baseline → final | plan-accessors-null | nyxus | reference | 32 | +0 |
| baseline → final | text-empty | nyxus | reference | 32 | +0 |
| baseline → final | text-valid | nyxus | reference | 32 | +0 |
| baseline → final | text-utf8-full | nyxus | reference | 32 | +0 |
| baseline → final | text-overlength | nyxus | reference | 32 | +0 |
| baseline → final | key-codec | nyxus | reference | 32 | +0 |
| baseline → final | owning-projected | nyxus | reference | 32 | +0 |
| baseline → final | owning-body | nyxus | reference | 32 | +0 |
| baseline → final | owning-contains | nyxus | reference | 32 | +0 |
| baseline → final | owning-replace | nyxus | reference | 32 | +0 |
| baseline → final | component-primary-empty | nyxus | reference | 32 | +0 |
| baseline → final | component-primary | nyxus | reference | 32 | +0 |
| baseline → final | component-primary | nyxus | reference | 1024 | +0 |
| baseline → final | component-composed-five-empty | nyxus | reference | 32 | +0 |
| baseline → final | component-composed-five | nyxus | reference | 32 | +0 |
| baseline → final | component-composed-five | nyxus | reference | 1024 | +0 |
| baseline → final | component-validation | nyxus | reference | 32 | +0 |
| baseline → final | component-projections | nyxus | reference | 32 | +0 |
| baseline → final | component-index-0-empty | nyxus | reference | 32 | +0 |
| baseline → final | component-index-0 | nyxus | reference | 32 | +0 |
| baseline → final | component-index-0 | nyxus | reference | 1024 | +0 |
| baseline → final | component-index-1-empty | nyxus | reference | 32 | +0 |
| baseline → final | component-index-1 | nyxus | reference | 32 | +0 |
| baseline → final | component-index-1 | nyxus | reference | 1024 | +0 |
| baseline → final | component-index-2-empty | nyxus | reference | 32 | +0 |
| baseline → final | component-index-2 | nyxus | reference | 32 | +0 |
| baseline → final | component-index-2 | nyxus | reference | 1024 | +0 |
| baseline → final | component-index-3-empty | nyxus | reference | 32 | +0 |
| baseline → final | component-index-3 | nyxus | reference | 32 | +0 |
| baseline → final | component-index-3 | nyxus | reference | 1024 | +0 |
| baseline → final | component-unique-map | nyxus | reference | 32 | +0 |
| baseline → final | component-unique-set | nyxus | reference | 32 | +0 |
| baseline → final | component-sorted-build | nyxus | reference | 32 | +0 |
| baseline → final | migration-12 | nyxus | reference | 32 | +0 |
| baseline → final | migration-20 | nyxus | reference | 32 | +0 |
| baseline → final | migration-20 | nyxus | reference | 1024 | +0 |
| baseline → final | migration-21 | nyxus | reference | 32 | +0 |
| baseline → final | migration-21 | nyxus | reference | 1024 | +0 |
| baseline → final | migration-22 | nyxus | reference | 32 | +0 |
| baseline → final | migration-22 | nyxus | reference | 1024 | +0 |
| baseline → final | migration-23 | nyxus | reference | 32 | +0 |
| baseline → final | migration-24 | nyxus | reference | 32 | +0 |
| baseline → final | migration-24 | nyxus | reference | 1024 | +0 |
| baseline → final | migration-26 | nyxus | reference | 32 | +0 |
| baseline → final | migration-bad-final-parent | nyxus | reference | 32 | +0 |
| baseline → final | migration-bad-final-parent | nyxus | reference | 1024 | +0 |
| baseline → final | migration-late-trap | nyxus | reference | 32 | +0 |
| baseline → final | migration-late-trap | nyxus | reference | 1024 | +0 |
| baseline → final | migration-mapper-refusal | nyxus | reference | 32 | +0 |
| baseline → final | migration-mapper-refusal | nyxus | reference | 1024 | +0 |
| baseline → final | remove-missing-tiny-byte-budget | nyxus | reference | 32 | +0 |
| baseline → final | remove-present-tiny-byte-budget | nyxus | reference | 32 | +0 |
| baseline → final | remove-effects-missing-tiny-byte-budget | nyxus | reference | 32 | +0 |
| baseline → final | remove-effects-present-tiny-byte-budget | nyxus | reference | 32 | +0 |
| baseline → final | frame-hit | nyxus | flat | 32 | +0 |
| baseline → final | frame-hit | nyxus | flat | 1024 | +0 |
| baseline → final | read-empty-hit | nyxus | flat | 32 | +0 |
| baseline → final | read-empty-hit | nyxus | flat | 1024 | +0 |
| baseline → final | db-with-row-hit | nyxus | flat | 32 | +0 |
| baseline → final | db-with-row-hit | nyxus | flat | 1024 | +0 |
| baseline → final | db-with-row-miss | nyxus | flat | 32 | +0 |
| baseline → final | table-with-row-hit | nyxus | flat | 32 | +0 |
| baseline → final | table-with-row-hit | nyxus | flat | 1024 | +0 |
| baseline → final | table-with-row-miss | nyxus | flat | 32 | +0 |
| baseline → final | db-contains-hit | nyxus | flat | 32 | +0 |
| baseline → final | db-contains-hit | nyxus | flat | 1024 | +0 |
| baseline → final | db-contains-miss | nyxus | flat | 32 | +0 |
| baseline → final | table-contains-hit | nyxus | flat | 32 | +0 |
| baseline → final | table-contains-hit | nyxus | flat | 1024 | +0 |
| baseline → final | table-contains-miss | nyxus | flat | 32 | +0 |
| baseline → final | length-nonempty | nyxus | flat | 32 | +0 |
| baseline → final | length-nonempty | nyxus | flat | 1024 | +0 |
| baseline → final | length-zero | nyxus | flat | 32 | +0 |
| baseline → final | empty-nonempty | nyxus | flat | 32 | +0 |
| baseline → final | empty-nonempty | nyxus | flat | 1024 | +0 |
| baseline → final | empty-zero | nyxus | flat | 32 | +0 |
| baseline → final | scan-keys-all | nyxus | flat | 32 | +0 |
| baseline → final | scan-keys-all | nyxus | flat | 1024 | +0 |
| baseline → final | scan-keys-zero | nyxus | flat | 32 | +0 |
| baseline → final | scan-keys-bounded | nyxus | flat | 32 | +0 |
| baseline → final | scan-keys-after | nyxus | flat | 32 | +0 |
| baseline → final | scan-keys-reversed | nyxus | flat | 32 | +0 |
| baseline → final | scan-keys-empty | nyxus | flat | 32 | +0 |
| baseline → final | scan-keys-bad-kind | nyxus | flat | 32 | +0 |
| baseline → final | rows-all | nyxus | flat | 32 | +0 |
| baseline → final | rows-all | nyxus | flat | 1024 | +0 |
| baseline → final | rows-prefix | nyxus | flat | 32 | +0 |
| baseline → final | rows-zero | nyxus | flat | 32 | +0 |
| baseline → final | rows-filter | nyxus | flat | 32 | +0 |
| baseline → final | rows-mapper-first | nyxus | flat | 32 | +0 |
| baseline → final | rows-mapper-third | nyxus | flat | 32 | +0 |
| baseline → final | rows-empty | nyxus | flat | 32 | +0 |
| baseline → final | rows-bounded | nyxus | flat | 32 | +0 |
| baseline → final | visit-all | nyxus | flat | 32 | +0 |
| baseline → final | visit-all | nyxus | flat | 1024 | +0 |
| baseline → final | visit-prefix | nyxus | flat | 32 | +0 |
| baseline → final | visit-zero | nyxus | flat | 32 | +0 |
| baseline → final | visit-filter | nyxus | flat | 32 | +0 |
| baseline → final | visit-mapper-first | nyxus | flat | 32 | +0 |
| baseline → final | visit-mapper-third | nyxus | flat | 32 | +0 |
| baseline → final | visit-empty | nyxus | flat | 32 | +0 |
| baseline → final | visit-bounded | nyxus | flat | 32 | +0 |
| baseline → final | lookup-ordered | nyxus | flat | 32 | +0 |
| baseline → final | lookup-prefix | nyxus | flat | 32 | +0 |
| baseline → final | lookup-take | nyxus | flat | 32 | +0 |
| baseline → final | lookup-zero | nyxus | flat | 32 | +0 |
| baseline → final | lookup-filter | nyxus | flat | 32 | +0 |
| baseline → final | lookup-error | nyxus | flat | 32 | +0 |
| baseline → final | rows-hint-initial | nyxus | flat | 32 | +0 |
| baseline → final | rows-hint-partial | nyxus | flat | 32 | +0 |
| baseline → final | rows-hint-filter | nyxus | flat | 32 | +0 |
| baseline → final | rows-hint-exhausted | nyxus | flat | 32 | +0 |
| baseline → final | lookup-hint-initial | nyxus | flat | 32 | +0 |
| baseline → final | lookup-hint-partial | nyxus | flat | 32 | +0 |
| baseline → final | lookup-hint-filter | nyxus | flat | 32 | +0 |
| baseline → final | lookup-hint-exhausted | nyxus | flat | 32 | +0 |
| baseline → final | entries-hint-initial | nyxus | flat | 32 | +0 |
| baseline → final | entries-hint-partial | nyxus | flat | 32 | +0 |
| baseline → final | entries-hint-filter | nyxus | flat | 32 | +0 |
| baseline → final | entries-hint-exhausted | nyxus | flat | 32 | +0 |
| baseline → final | index-view | nyxus | flat | 32 | +0 |
| baseline → final | query-view | nyxus | flat | 32 | +0 |
| baseline → final | custom-query | nyxus | flat | 32 | +0 |
| baseline → final | index-length | nyxus | flat | 32 | +0 |
| baseline → final | index-length | nyxus | flat | 1024 | +0 |
| baseline → final | index-length-zero | nyxus | flat | 32 | +0 |
| baseline → final | index-empty | nyxus | flat | 32 | +0 |
| baseline → final | index-empty | nyxus | flat | 1024 | +0 |
| baseline → final | index-empty-zero | nyxus | flat | 32 | +0 |
| baseline → final | index-first-hit | nyxus | flat | 32 | +0 |
| baseline → final | index-first-miss | nyxus | flat | 32 | +0 |
| baseline → final | index-first-name | nyxus | flat | 32 | +0 |
| baseline → final | index-scan-score | nyxus | flat | 32 | +0 |
| baseline → final | index-scan-score | nyxus | flat | 1024 | +0 |
| baseline → final | index-scan-zero | nyxus | flat | 32 | +0 |
| baseline → final | index-scan-country-after | nyxus | flat | 32 | +0 |
| baseline → final | index-scan-text | nyxus | flat | 32 | +0 |
| baseline → final | index-scan-bounds | nyxus | flat | 32 | +0 |
| baseline → final | index-scan-empty | nyxus | flat | 32 | +0 |
| baseline → final | entries-score | nyxus | flat | 32 | +0 |
| baseline → final | entries-score | nyxus | flat | 1024 | +0 |
| baseline → final | entries-zero | nyxus | flat | 32 | +0 |
| baseline → final | entries-country-after | nyxus | flat | 32 | +0 |
| baseline → final | entries-text | nyxus | flat | 32 | +0 |
| baseline → final | entries-bounds | nyxus | flat | 32 | +0 |
| baseline → final | entries-empty | nyxus | flat | 32 | +0 |
| baseline → final | index-rows-score | nyxus | flat | 32 | +0 |
| baseline → final | index-rows-score | nyxus | flat | 1024 | +0 |
| baseline → final | index-rows-zero | nyxus | flat | 32 | +0 |
| baseline → final | index-rows-country-after | nyxus | flat | 32 | +0 |
| baseline → final | index-rows-text | nyxus | flat | 32 | +0 |
| baseline → final | index-rows-bounds | nyxus | flat | 32 | +0 |
| baseline → final | index-rows-empty | nyxus | flat | 32 | +0 |
| baseline → final | descending-tie-order | nyxus | flat | 32 | +0 |
| baseline → final | composite-range | nyxus | flat | 32 | +0 |
| baseline → final | insert-table-0 | nyxus | flat | 32 | +0 |
| baseline → final | insert-table-0 | nyxus | flat | 1024 | +0 |
| baseline → final | insert-table-1 | nyxus | flat | 32 | +0 |
| baseline → final | insert-table-2 | nyxus | flat | 32 | +0 |
| baseline → final | insert-table-2 | nyxus | flat | 1024 | +0 |
| baseline → final | insert-table-3 | nyxus | flat | 32 | +0 |
| baseline → final | insert-table-4 | nyxus | flat | 32 | +0 |
| baseline → final | insert-table-10 | nyxus | flat | 32 | +0 |
| baseline → final | insert-table-11 | nyxus | flat | 32 | +0 |
| baseline → final | insert-four-minimum | nyxus | flat | 32 | +0 |
| baseline → final | insert-duplicate | nyxus | flat | 32 | +0 |
| baseline → final | insert-invalid-age | nyxus | flat | 32 | +0 |
| baseline → final | insert-long-name | nyxus | flat | 32 | +0 |
| baseline → final | insert-unique | nyxus | flat | 32 | +0 |
| baseline → final | insert-sparse-absent | nyxus | flat | 32 | +0 |
| baseline → final | insert-missing-parent | nyxus | flat | 32 | +0 |
| baseline → final | insert-bad-canonical-null | nyxus | flat | 32 | +0 |
| baseline → final | insert-self-reference | nyxus | flat | 32 | +0 |
| baseline → final | replace-same | nyxus | flat | 32 | +0 |
| baseline → final | replace-score-only | nyxus | flat | 32 | +0 |
| baseline → final | replace-score-only | nyxus | flat | 1024 | +0 |
| baseline → final | replace-all-indexes | nyxus | flat | 32 | +0 |
| baseline → final | replace-missing | nyxus | flat | 32 | +0 |
| baseline → final | replace-invalid | nyxus | flat | 32 | +0 |
| baseline → final | upsert-same | nyxus | flat | 32 | +0 |
| baseline → final | upsert-score-only | nyxus | flat | 32 | +0 |
| baseline → final | upsert-score-only | nyxus | flat | 1024 | +0 |
| baseline → final | upsert-all-indexes | nyxus | flat | 32 | +0 |
| baseline → final | upsert-missing | nyxus | flat | 32 | +0 |
| baseline → final | upsert-invalid | nyxus | flat | 32 | +0 |
| baseline → final | update-same | nyxus | flat | 32 | +0 |
| baseline → final | update-score-only | nyxus | flat | 32 | +0 |
| baseline → final | update-score-only | nyxus | flat | 1024 | +0 |
| baseline → final | update-all-indexes | nyxus | flat | 32 | +0 |
| baseline → final | update-missing | nyxus | flat | 32 | +0 |
| baseline → final | update-invalid | nyxus | flat | 32 | +0 |
| baseline → final | update-factory-refusal | nyxus | flat | 32 | +0 |
| baseline → final | replace-unique-refusal | nyxus | flat | 32 | +0 |
| baseline → final | replace-sparse-absence | nyxus | flat | 32 | +0 |
| baseline → final | replace-sparse-presence | nyxus | flat | 32 | +0 |
| baseline → final | insert-batch-0 | nyxus | flat | 32 | +0 |
| baseline → final | insert-batch-1 | nyxus | flat | 32 | +0 |
| baseline → final | insert-batch-16 | nyxus | flat | 32 | +0 |
| baseline → final | insert-batch-100 | nyxus | flat | 32 | +0 |
| baseline → final | insert-batch-failure-0 | nyxus | flat | 32 | +0 |
| baseline → final | insert-batch-failure-7 | nyxus | flat | 32 | +0 |
| baseline → final | insert-batch-failure-15 | nyxus | flat | 32 | +0 |
| baseline → final | insert-batch-suffix | nyxus | flat | 32 | +0 |
| baseline → final | replace-batch-0 | nyxus | flat | 32 | +0 |
| baseline → final | replace-batch-1 | nyxus | flat | 32 | +0 |
| baseline → final | replace-batch-16 | nyxus | flat | 32 | +0 |
| baseline → final | replace-batch-100 | nyxus | flat | 32 | +0 |
| baseline → final | replace-batch-failure-0 | nyxus | flat | 32 | +0 |
| baseline → final | replace-batch-failure-7 | nyxus | flat | 32 | +0 |
| baseline → final | replace-batch-failure-15 | nyxus | flat | 32 | +0 |
| baseline → final | replace-batch-suffix | nyxus | flat | 32 | +0 |
| baseline → final | upsert-batch-0 | nyxus | flat | 32 | +0 |
| baseline → final | upsert-batch-1 | nyxus | flat | 32 | +0 |
| baseline → final | upsert-batch-16 | nyxus | flat | 32 | +0 |
| baseline → final | upsert-batch-100 | nyxus | flat | 32 | +0 |
| baseline → final | upsert-batch-failure-0 | nyxus | flat | 32 | +0 |
| baseline → final | upsert-batch-failure-7 | nyxus | flat | 32 | +0 |
| baseline → final | upsert-batch-failure-15 | nyxus | flat | 32 | +0 |
| baseline → final | upsert-batch-suffix | nyxus | flat | 32 | +0 |
| baseline → final | atomic-success | nyxus | flat | 32 | +0 |
| baseline → final | atomic-late-refusal | nyxus | flat | 32 | +0 |
| baseline → final | atomic-explicit-trap | nyxus | flat | 32 | +0 |
| baseline → final | atomic-factory-trap | nyxus | flat | 32 | +0 |
| baseline → final | remove-existing | nyxus | flat | 32 | +0 |
| baseline → final | remove-existing | nyxus | flat | 1024 | +0 |
| baseline → final | remove-missing | nyxus | flat | 32 | +0 |
| baseline → final | remove-effects-existing | nyxus | flat | 32 | +0 |
| baseline → final | remove-effects-existing | nyxus | flat | 1024 | +0 |
| baseline → final | remove-effects-missing | nyxus | flat | 32 | +0 |
| baseline → final | remove-many-two | nyxus | flat | 32 | +0 |
| baseline → final | remove-many-duplicates | nyxus | flat | 32 | +0 |
| baseline → final | remove-many-missing | nyxus | flat | 32 | +0 |
| baseline → final | clear-table | nyxus | flat | 32 | +0 |
| baseline → final | clear-table | nyxus | flat | 1024 | +0 |
| baseline → final | clear-table-empty | nyxus | flat | 32 | +0 |
| baseline → final | clear-table-zero-rows | nyxus | flat | 32 | +0 |
| baseline → final | clear-table-zero-edges | nyxus | flat | 32 | +0 |
| baseline → final | clear-table-zero-bytes | nyxus | flat | 32 | +0 |
| baseline → final | clear-table-bound-rows | nyxus | flat | 32 | +0 |
| baseline → final | clear-table-bound-bytes | nyxus | flat | 32 | +0 |
| baseline → final | clear-all | nyxus | flat | 32 | +0 |
| baseline → final | clear-all | nyxus | flat | 1024 | +0 |
| baseline → final | clear-all-empty | nyxus | flat | 32 | +0 |
| baseline → final | clear-all-zero-rows | nyxus | flat | 32 | +0 |
| baseline → final | clear-all-zero-bytes | nyxus | flat | 32 | +0 |
| baseline → final | clear-all-bound-rows | nyxus | flat | 32 | +0 |
| baseline → final | clear-all-bound-bytes | nyxus | flat | 32 | +0 |
| baseline → final | relationship-cascade | nyxus | flat | 32 | +0 |
| baseline → final | relationship-restrict | nyxus | flat | 32 | +0 |
| baseline → final | relationship-null | nyxus | flat | 32 | +0 |
| baseline → final | relationship-null-conflict | nyxus | flat | 32 | +0 |
| baseline → final | relationship-null-grouped | nyxus | flat | 32 | +0 |
| baseline → final | relationship-null-alias | nyxus | flat | 32 | +0 |
| baseline → final | relationship-cascade-bound-rows | nyxus | flat | 32 | +0 |
| baseline → final | relationship-cascade-bound-edges | nyxus | flat | 32 | +0 |
| baseline → final | relationship-cascade-bound-bytes | nyxus | flat | 32 | +0 |
| baseline → final | relationship-cycle-diamond | nyxus | flat | 32 | +0 |
| baseline → final | bind-full-world | nyxus | flat | 32 | +0 |
| baseline → final | create-attach-bind | nyxus | flat | 32 | +0 |
| baseline → final | planner-empty | nyxus | flat | 32 | +0 |
| baseline → final | planner-cascade | nyxus | flat | 32 | +0 |
| baseline → final | planner-restrict | nyxus | flat | 32 | +0 |
| baseline → final | planner-null | nyxus | flat | 32 | +0 |
| baseline → final | plan-accessors-empty | nyxus | flat | 32 | +0 |
| baseline → final | plan-accessors-cascade | nyxus | flat | 32 | +0 |
| baseline → final | plan-accessors-restrict | nyxus | flat | 32 | +0 |
| baseline → final | plan-accessors-null | nyxus | flat | 32 | +0 |
| baseline → final | text-empty | nyxus | flat | 32 | +0 |
| baseline → final | text-valid | nyxus | flat | 32 | +0 |
| baseline → final | text-utf8-full | nyxus | flat | 32 | +0 |
| baseline → final | text-overlength | nyxus | flat | 32 | +0 |
| baseline → final | key-codec | nyxus | flat | 32 | +0 |
| baseline → final | owning-projected | nyxus | flat | 32 | +0 |
| baseline → final | owning-body | nyxus | flat | 32 | +0 |
| baseline → final | owning-contains | nyxus | flat | 32 | +0 |
| baseline → final | owning-replace | nyxus | flat | 32 | +0 |
| baseline → final | component-primary-empty | nyxus | flat | 32 | +0 |
| baseline → final | component-primary | nyxus | flat | 32 | +0 |
| baseline → final | component-primary | nyxus | flat | 1024 | +0 |
| baseline → final | component-composed-five-empty | nyxus | flat | 32 | +0 |
| baseline → final | component-composed-five | nyxus | flat | 32 | +0 |
| baseline → final | component-composed-five | nyxus | flat | 1024 | +0 |
| baseline → final | component-validation | nyxus | flat | 32 | +0 |
| baseline → final | component-projections | nyxus | flat | 32 | +0 |
| baseline → final | component-index-0-empty | nyxus | flat | 32 | +0 |
| baseline → final | component-index-0 | nyxus | flat | 32 | +0 |
| baseline → final | component-index-0 | nyxus | flat | 1024 | +0 |
| baseline → final | component-index-1-empty | nyxus | flat | 32 | +0 |
| baseline → final | component-index-1 | nyxus | flat | 32 | +0 |
| baseline → final | component-index-1 | nyxus | flat | 1024 | +0 |
| baseline → final | component-index-2-empty | nyxus | flat | 32 | +0 |
| baseline → final | component-index-2 | nyxus | flat | 32 | +0 |
| baseline → final | component-index-2 | nyxus | flat | 1024 | +0 |
| baseline → final | component-index-3-empty | nyxus | flat | 32 | +0 |
| baseline → final | component-index-3 | nyxus | flat | 32 | +0 |
| baseline → final | component-index-3 | nyxus | flat | 1024 | +0 |
| baseline → final | component-unique-map | nyxus | flat | 32 | +0 |
| baseline → final | component-unique-set | nyxus | flat | 32 | +0 |
| baseline → final | component-sorted-build | nyxus | flat | 32 | +0 |
| baseline → final | migration-12 | nyxus | flat | 32 | +0 |
| baseline → final | migration-20 | nyxus | flat | 32 | +0 |
| baseline → final | migration-20 | nyxus | flat | 1024 | +0 |
| baseline → final | migration-21 | nyxus | flat | 32 | +0 |
| baseline → final | migration-21 | nyxus | flat | 1024 | +0 |
| baseline → final | migration-22 | nyxus | flat | 32 | +0 |
| baseline → final | migration-22 | nyxus | flat | 1024 | +0 |
| baseline → final | migration-23 | nyxus | flat | 32 | +0 |
| baseline → final | migration-24 | nyxus | flat | 32 | +0 |
| baseline → final | migration-24 | nyxus | flat | 1024 | +0 |
| baseline → final | migration-26 | nyxus | flat | 32 | +0 |
| baseline → final | migration-bad-final-parent | nyxus | flat | 32 | +0 |
| baseline → final | migration-bad-final-parent | nyxus | flat | 1024 | +0 |
| baseline → final | migration-late-trap | nyxus | flat | 32 | +0 |
| baseline → final | migration-late-trap | nyxus | flat | 1024 | +0 |
| baseline → final | migration-mapper-refusal | nyxus | flat | 32 | +0 |
| baseline → final | migration-mapper-refusal | nyxus | flat | 1024 | +0 |
| baseline → final | remove-missing-tiny-byte-budget | nyxus | flat | 32 | +0 |
| baseline → final | remove-present-tiny-byte-budget | nyxus | flat | 32 | +0 |
| baseline → final | remove-effects-missing-tiny-byte-budget | nyxus | flat | 32 | +0 |
| baseline → final | remove-effects-present-tiny-byte-budget | nyxus | flat | 32 | +0 |
| baseline → final | frame-hit | hylix | reference | 32 | +0 |
| baseline → final | frame-hit | hylix | reference | 1024 | +0 |
| baseline → final | read-empty-hit | hylix | reference | 32 | +0 |
| baseline → final | read-empty-hit | hylix | reference | 1024 | +0 |
| baseline → final | db-with-row-hit | hylix | reference | 32 | +0 |
| baseline → final | db-with-row-hit | hylix | reference | 1024 | +0 |
| baseline → final | db-with-row-miss | hylix | reference | 32 | +0 |
| baseline → final | table-with-row-hit | hylix | reference | 32 | +0 |
| baseline → final | table-with-row-hit | hylix | reference | 1024 | +0 |
| baseline → final | table-with-row-miss | hylix | reference | 32 | +0 |
| baseline → final | db-contains-hit | hylix | reference | 32 | +0 |
| baseline → final | db-contains-hit | hylix | reference | 1024 | +0 |
| baseline → final | db-contains-miss | hylix | reference | 32 | +0 |
| baseline → final | table-contains-hit | hylix | reference | 32 | +0 |
| baseline → final | table-contains-hit | hylix | reference | 1024 | +0 |
| baseline → final | table-contains-miss | hylix | reference | 32 | +0 |
| baseline → final | length-nonempty | hylix | reference | 32 | +0 |
| baseline → final | length-nonempty | hylix | reference | 1024 | +0 |
| baseline → final | length-zero | hylix | reference | 32 | +0 |
| baseline → final | empty-nonempty | hylix | reference | 32 | +0 |
| baseline → final | empty-nonempty | hylix | reference | 1024 | +0 |
| baseline → final | empty-zero | hylix | reference | 32 | +0 |
| baseline → final | scan-keys-all | hylix | reference | 32 | +0 |
| baseline → final | scan-keys-all | hylix | reference | 1024 | +0 |
| baseline → final | scan-keys-zero | hylix | reference | 32 | +0 |
| baseline → final | scan-keys-bounded | hylix | reference | 32 | +0 |
| baseline → final | scan-keys-after | hylix | reference | 32 | +0 |
| baseline → final | scan-keys-reversed | hylix | reference | 32 | +0 |
| baseline → final | scan-keys-empty | hylix | reference | 32 | +0 |
| baseline → final | scan-keys-bad-kind | hylix | reference | 32 | +0 |
| baseline → final | rows-all | hylix | reference | 32 | +0 |
| baseline → final | rows-all | hylix | reference | 1024 | +0 |
| baseline → final | rows-prefix | hylix | reference | 32 | +0 |
| baseline → final | rows-zero | hylix | reference | 32 | +0 |
| baseline → final | rows-filter | hylix | reference | 32 | +0 |
| baseline → final | rows-mapper-first | hylix | reference | 32 | +0 |
| baseline → final | rows-mapper-third | hylix | reference | 32 | +0 |
| baseline → final | rows-empty | hylix | reference | 32 | +0 |
| baseline → final | rows-bounded | hylix | reference | 32 | +0 |
| baseline → final | visit-all | hylix | reference | 32 | +0 |
| baseline → final | visit-all | hylix | reference | 1024 | +0 |
| baseline → final | visit-prefix | hylix | reference | 32 | +0 |
| baseline → final | visit-zero | hylix | reference | 32 | +0 |
| baseline → final | visit-filter | hylix | reference | 32 | +0 |
| baseline → final | visit-mapper-first | hylix | reference | 32 | +0 |
| baseline → final | visit-mapper-third | hylix | reference | 32 | +0 |
| baseline → final | visit-empty | hylix | reference | 32 | +0 |
| baseline → final | visit-bounded | hylix | reference | 32 | +0 |
| baseline → final | lookup-ordered | hylix | reference | 32 | +0 |
| baseline → final | lookup-prefix | hylix | reference | 32 | +0 |
| baseline → final | lookup-take | hylix | reference | 32 | +0 |
| baseline → final | lookup-zero | hylix | reference | 32 | +0 |
| baseline → final | lookup-filter | hylix | reference | 32 | +0 |
| baseline → final | lookup-error | hylix | reference | 32 | +0 |
| baseline → final | rows-hint-initial | hylix | reference | 32 | +0 |
| baseline → final | rows-hint-partial | hylix | reference | 32 | +0 |
| baseline → final | rows-hint-filter | hylix | reference | 32 | +0 |
| baseline → final | rows-hint-exhausted | hylix | reference | 32 | +0 |
| baseline → final | lookup-hint-initial | hylix | reference | 32 | +0 |
| baseline → final | lookup-hint-partial | hylix | reference | 32 | +0 |
| baseline → final | lookup-hint-filter | hylix | reference | 32 | +0 |
| baseline → final | lookup-hint-exhausted | hylix | reference | 32 | +0 |
| baseline → final | entries-hint-initial | hylix | reference | 32 | +0 |
| baseline → final | entries-hint-partial | hylix | reference | 32 | +0 |
| baseline → final | entries-hint-filter | hylix | reference | 32 | +0 |
| baseline → final | entries-hint-exhausted | hylix | reference | 32 | +0 |
| baseline → final | index-view | hylix | reference | 32 | +0 |
| baseline → final | query-view | hylix | reference | 32 | +0 |
| baseline → final | custom-query | hylix | reference | 32 | +0 |
| baseline → final | index-length | hylix | reference | 32 | +0 |
| baseline → final | index-length | hylix | reference | 1024 | +0 |
| baseline → final | index-length-zero | hylix | reference | 32 | +0 |
| baseline → final | index-empty | hylix | reference | 32 | +0 |
| baseline → final | index-empty | hylix | reference | 1024 | +0 |
| baseline → final | index-empty-zero | hylix | reference | 32 | +0 |
| baseline → final | index-first-hit | hylix | reference | 32 | +0 |
| baseline → final | index-first-miss | hylix | reference | 32 | +0 |
| baseline → final | index-first-name | hylix | reference | 32 | +0 |
| baseline → final | index-scan-score | hylix | reference | 32 | +0 |
| baseline → final | index-scan-score | hylix | reference | 1024 | +0 |
| baseline → final | index-scan-zero | hylix | reference | 32 | +0 |
| baseline → final | index-scan-country-after | hylix | reference | 32 | +0 |
| baseline → final | index-scan-text | hylix | reference | 32 | +0 |
| baseline → final | index-scan-bounds | hylix | reference | 32 | +0 |
| baseline → final | index-scan-empty | hylix | reference | 32 | +0 |
| baseline → final | entries-score | hylix | reference | 32 | +0 |
| baseline → final | entries-score | hylix | reference | 1024 | +0 |
| baseline → final | entries-zero | hylix | reference | 32 | +0 |
| baseline → final | entries-country-after | hylix | reference | 32 | +0 |
| baseline → final | entries-text | hylix | reference | 32 | +0 |
| baseline → final | entries-bounds | hylix | reference | 32 | +0 |
| baseline → final | entries-empty | hylix | reference | 32 | +0 |
| baseline → final | index-rows-score | hylix | reference | 32 | +0 |
| baseline → final | index-rows-score | hylix | reference | 1024 | +0 |
| baseline → final | index-rows-zero | hylix | reference | 32 | +0 |
| baseline → final | index-rows-country-after | hylix | reference | 32 | +0 |
| baseline → final | index-rows-text | hylix | reference | 32 | +0 |
| baseline → final | index-rows-bounds | hylix | reference | 32 | +0 |
| baseline → final | index-rows-empty | hylix | reference | 32 | +0 |
| baseline → final | descending-tie-order | hylix | reference | 32 | +0 |
| baseline → final | composite-range | hylix | reference | 32 | +0 |
| baseline → final | insert-table-0 | hylix | reference | 32 | +0 |
| baseline → final | insert-table-0 | hylix | reference | 1024 | +0 |
| baseline → final | insert-table-1 | hylix | reference | 32 | +0 |
| baseline → final | insert-table-2 | hylix | reference | 32 | +0 |
| baseline → final | insert-table-2 | hylix | reference | 1024 | +0 |
| baseline → final | insert-table-3 | hylix | reference | 32 | +0 |
| baseline → final | insert-table-4 | hylix | reference | 32 | +0 |
| baseline → final | insert-table-10 | hylix | reference | 32 | +0 |
| baseline → final | insert-table-11 | hylix | reference | 32 | +0 |
| baseline → final | insert-four-minimum | hylix | reference | 32 | +0 |
| baseline → final | insert-duplicate | hylix | reference | 32 | +0 |
| baseline → final | insert-invalid-age | hylix | reference | 32 | +0 |
| baseline → final | insert-long-name | hylix | reference | 32 | +0 |
| baseline → final | insert-unique | hylix | reference | 32 | +0 |
| baseline → final | insert-sparse-absent | hylix | reference | 32 | +0 |
| baseline → final | insert-missing-parent | hylix | reference | 32 | +0 |
| baseline → final | insert-bad-canonical-null | hylix | reference | 32 | +0 |
| baseline → final | insert-self-reference | hylix | reference | 32 | +0 |
| baseline → final | replace-same | hylix | reference | 32 | +0 |
| baseline → final | replace-score-only | hylix | reference | 32 | +0 |
| baseline → final | replace-score-only | hylix | reference | 1024 | +0 |
| baseline → final | replace-all-indexes | hylix | reference | 32 | +0 |
| baseline → final | replace-missing | hylix | reference | 32 | +0 |
| baseline → final | replace-invalid | hylix | reference | 32 | +0 |
| baseline → final | upsert-same | hylix | reference | 32 | +0 |
| baseline → final | upsert-score-only | hylix | reference | 32 | +0 |
| baseline → final | upsert-score-only | hylix | reference | 1024 | +0 |
| baseline → final | upsert-all-indexes | hylix | reference | 32 | +0 |
| baseline → final | upsert-missing | hylix | reference | 32 | +0 |
| baseline → final | upsert-invalid | hylix | reference | 32 | +0 |
| baseline → final | update-same | hylix | reference | 32 | +0 |
| baseline → final | update-score-only | hylix | reference | 32 | +0 |
| baseline → final | update-score-only | hylix | reference | 1024 | +0 |
| baseline → final | update-all-indexes | hylix | reference | 32 | +0 |
| baseline → final | update-missing | hylix | reference | 32 | +0 |
| baseline → final | update-invalid | hylix | reference | 32 | +0 |
| baseline → final | update-factory-refusal | hylix | reference | 32 | +0 |
| baseline → final | replace-unique-refusal | hylix | reference | 32 | +0 |
| baseline → final | replace-sparse-absence | hylix | reference | 32 | +0 |
| baseline → final | replace-sparse-presence | hylix | reference | 32 | +0 |
| baseline → final | insert-batch-0 | hylix | reference | 32 | +0 |
| baseline → final | insert-batch-1 | hylix | reference | 32 | +0 |
| baseline → final | insert-batch-16 | hylix | reference | 32 | +0 |
| baseline → final | insert-batch-100 | hylix | reference | 32 | +0 |
| baseline → final | insert-batch-failure-0 | hylix | reference | 32 | +0 |
| baseline → final | insert-batch-failure-7 | hylix | reference | 32 | +0 |
| baseline → final | insert-batch-failure-15 | hylix | reference | 32 | +0 |
| baseline → final | insert-batch-suffix | hylix | reference | 32 | +0 |
| baseline → final | replace-batch-0 | hylix | reference | 32 | +0 |
| baseline → final | replace-batch-1 | hylix | reference | 32 | +0 |
| baseline → final | replace-batch-16 | hylix | reference | 32 | +0 |
| baseline → final | replace-batch-100 | hylix | reference | 32 | +0 |
| baseline → final | replace-batch-failure-0 | hylix | reference | 32 | +0 |
| baseline → final | replace-batch-failure-7 | hylix | reference | 32 | +0 |
| baseline → final | replace-batch-failure-15 | hylix | reference | 32 | +0 |
| baseline → final | replace-batch-suffix | hylix | reference | 32 | +0 |
| baseline → final | upsert-batch-0 | hylix | reference | 32 | +0 |
| baseline → final | upsert-batch-1 | hylix | reference | 32 | +0 |
| baseline → final | upsert-batch-16 | hylix | reference | 32 | +0 |
| baseline → final | upsert-batch-100 | hylix | reference | 32 | +0 |
| baseline → final | upsert-batch-failure-0 | hylix | reference | 32 | +0 |
| baseline → final | upsert-batch-failure-7 | hylix | reference | 32 | +0 |
| baseline → final | upsert-batch-failure-15 | hylix | reference | 32 | +0 |
| baseline → final | upsert-batch-suffix | hylix | reference | 32 | +0 |
| baseline → final | atomic-success | hylix | reference | 32 | +0 |
| baseline → final | atomic-late-refusal | hylix | reference | 32 | +0 |
| baseline → final | atomic-explicit-trap | hylix | reference | 32 | +0 |
| baseline → final | atomic-factory-trap | hylix | reference | 32 | +0 |
| baseline → final | remove-existing | hylix | reference | 32 | +0 |
| baseline → final | remove-existing | hylix | reference | 1024 | +0 |
| baseline → final | remove-missing | hylix | reference | 32 | +0 |
| baseline → final | remove-effects-existing | hylix | reference | 32 | +0 |
| baseline → final | remove-effects-existing | hylix | reference | 1024 | +0 |
| baseline → final | remove-effects-missing | hylix | reference | 32 | +0 |
| baseline → final | remove-many-two | hylix | reference | 32 | +0 |
| baseline → final | remove-many-duplicates | hylix | reference | 32 | +0 |
| baseline → final | remove-many-missing | hylix | reference | 32 | +0 |
| baseline → final | clear-table | hylix | reference | 32 | +0 |
| baseline → final | clear-table | hylix | reference | 1024 | +0 |
| baseline → final | clear-table-empty | hylix | reference | 32 | +0 |
| baseline → final | clear-table-zero-rows | hylix | reference | 32 | +0 |
| baseline → final | clear-table-zero-edges | hylix | reference | 32 | +0 |
| baseline → final | clear-table-zero-bytes | hylix | reference | 32 | +0 |
| baseline → final | clear-table-bound-rows | hylix | reference | 32 | +0 |
| baseline → final | clear-table-bound-bytes | hylix | reference | 32 | +0 |
| baseline → final | clear-all | hylix | reference | 32 | +0 |
| baseline → final | clear-all | hylix | reference | 1024 | +0 |
| baseline → final | clear-all-empty | hylix | reference | 32 | +0 |
| baseline → final | clear-all-zero-rows | hylix | reference | 32 | +0 |
| baseline → final | clear-all-zero-bytes | hylix | reference | 32 | +0 |
| baseline → final | clear-all-bound-rows | hylix | reference | 32 | +0 |
| baseline → final | clear-all-bound-bytes | hylix | reference | 32 | +0 |
| baseline → final | relationship-cascade | hylix | reference | 32 | +0 |
| baseline → final | relationship-restrict | hylix | reference | 32 | +0 |
| baseline → final | relationship-null | hylix | reference | 32 | +0 |
| baseline → final | relationship-null-conflict | hylix | reference | 32 | +0 |
| baseline → final | relationship-null-grouped | hylix | reference | 32 | +0 |
| baseline → final | relationship-null-alias | hylix | reference | 32 | +0 |
| baseline → final | relationship-cascade-bound-rows | hylix | reference | 32 | +0 |
| baseline → final | relationship-cascade-bound-edges | hylix | reference | 32 | +0 |
| baseline → final | relationship-cascade-bound-bytes | hylix | reference | 32 | +0 |
| baseline → final | relationship-cycle-diamond | hylix | reference | 32 | +0 |
| baseline → final | bind-full-world | hylix | reference | 32 | +0 |
| baseline → final | create-attach-bind | hylix | reference | 32 | +0 |
| baseline → final | planner-empty | hylix | reference | 32 | +0 |
| baseline → final | planner-cascade | hylix | reference | 32 | +0 |
| baseline → final | planner-restrict | hylix | reference | 32 | +0 |
| baseline → final | planner-null | hylix | reference | 32 | +0 |
| baseline → final | plan-accessors-empty | hylix | reference | 32 | +0 |
| baseline → final | plan-accessors-cascade | hylix | reference | 32 | +0 |
| baseline → final | plan-accessors-restrict | hylix | reference | 32 | +0 |
| baseline → final | plan-accessors-null | hylix | reference | 32 | +0 |
| baseline → final | text-empty | hylix | reference | 32 | +0 |
| baseline → final | text-valid | hylix | reference | 32 | +0 |
| baseline → final | text-utf8-full | hylix | reference | 32 | +0 |
| baseline → final | text-overlength | hylix | reference | 32 | +0 |
| baseline → final | key-codec | hylix | reference | 32 | +0 |
| baseline → final | owning-projected | hylix | reference | 32 | +0 |
| baseline → final | owning-body | hylix | reference | 32 | +0 |
| baseline → final | owning-contains | hylix | reference | 32 | +0 |
| baseline → final | owning-replace | hylix | reference | 32 | +0 |
| baseline → final | component-primary-empty | hylix | reference | 32 | +0 |
| baseline → final | component-primary | hylix | reference | 32 | +0 |
| baseline → final | component-primary | hylix | reference | 1024 | +0 |
| baseline → final | component-composed-five-empty | hylix | reference | 32 | +0 |
| baseline → final | component-composed-five | hylix | reference | 32 | +0 |
| baseline → final | component-composed-five | hylix | reference | 1024 | +0 |
| baseline → final | component-validation | hylix | reference | 32 | +0 |
| baseline → final | component-projections | hylix | reference | 32 | +0 |
| baseline → final | component-index-0-empty | hylix | reference | 32 | +0 |
| baseline → final | component-index-0 | hylix | reference | 32 | +0 |
| baseline → final | component-index-0 | hylix | reference | 1024 | +0 |
| baseline → final | component-index-1-empty | hylix | reference | 32 | +0 |
| baseline → final | component-index-1 | hylix | reference | 32 | +0 |
| baseline → final | component-index-1 | hylix | reference | 1024 | +0 |
| baseline → final | component-index-2-empty | hylix | reference | 32 | +0 |
| baseline → final | component-index-2 | hylix | reference | 32 | +0 |
| baseline → final | component-index-2 | hylix | reference | 1024 | +0 |
| baseline → final | component-index-3-empty | hylix | reference | 32 | +0 |
| baseline → final | component-index-3 | hylix | reference | 32 | +0 |
| baseline → final | component-index-3 | hylix | reference | 1024 | +0 |
| baseline → final | component-unique-map | hylix | reference | 32 | +0 |
| baseline → final | component-unique-set | hylix | reference | 32 | +0 |
| baseline → final | component-sorted-build | hylix | reference | 32 | +0 |
| baseline → final | migration-12 | hylix | reference | 32 | +0 |
| baseline → final | migration-20 | hylix | reference | 32 | +0 |
| baseline → final | migration-20 | hylix | reference | 1024 | +0 |
| baseline → final | migration-21 | hylix | reference | 32 | +0 |
| baseline → final | migration-21 | hylix | reference | 1024 | +0 |
| baseline → final | migration-22 | hylix | reference | 32 | +0 |
| baseline → final | migration-22 | hylix | reference | 1024 | +0 |
| baseline → final | migration-23 | hylix | reference | 32 | +0 |
| baseline → final | migration-24 | hylix | reference | 32 | +0 |
| baseline → final | migration-24 | hylix | reference | 1024 | +0 |
| baseline → final | migration-26 | hylix | reference | 32 | +0 |
| baseline → final | migration-bad-final-parent | hylix | reference | 32 | +0 |
| baseline → final | migration-bad-final-parent | hylix | reference | 1024 | +0 |
| baseline → final | migration-late-trap | hylix | reference | 32 | +0 |
| baseline → final | migration-late-trap | hylix | reference | 1024 | +0 |
| baseline → final | migration-mapper-refusal | hylix | reference | 32 | +0 |
| baseline → final | migration-mapper-refusal | hylix | reference | 1024 | +0 |
| baseline → final | remove-missing-tiny-byte-budget | hylix | reference | 32 | +0 |
| baseline → final | remove-present-tiny-byte-budget | hylix | reference | 32 | +0 |
| baseline → final | remove-effects-missing-tiny-byte-budget | hylix | reference | 32 | +0 |
| baseline → final | remove-effects-present-tiny-byte-budget | hylix | reference | 32 | +0 |
| baseline → final | frame-hit | hylix | flat | 32 | +0 |
| baseline → final | frame-hit | hylix | flat | 1024 | +0 |
| baseline → final | read-empty-hit | hylix | flat | 32 | +0 |
| baseline → final | read-empty-hit | hylix | flat | 1024 | +0 |
| baseline → final | db-with-row-hit | hylix | flat | 32 | +0 |
| baseline → final | db-with-row-hit | hylix | flat | 1024 | +0 |
| baseline → final | db-with-row-miss | hylix | flat | 32 | +0 |
| baseline → final | table-with-row-hit | hylix | flat | 32 | +0 |
| baseline → final | table-with-row-hit | hylix | flat | 1024 | +0 |
| baseline → final | table-with-row-miss | hylix | flat | 32 | +0 |
| baseline → final | db-contains-hit | hylix | flat | 32 | +0 |
| baseline → final | db-contains-hit | hylix | flat | 1024 | +0 |
| baseline → final | db-contains-miss | hylix | flat | 32 | +0 |
| baseline → final | table-contains-hit | hylix | flat | 32 | +0 |
| baseline → final | table-contains-hit | hylix | flat | 1024 | +0 |
| baseline → final | table-contains-miss | hylix | flat | 32 | +0 |
| baseline → final | length-nonempty | hylix | flat | 32 | +0 |
| baseline → final | length-nonempty | hylix | flat | 1024 | +0 |
| baseline → final | length-zero | hylix | flat | 32 | +0 |
| baseline → final | empty-nonempty | hylix | flat | 32 | +0 |
| baseline → final | empty-nonempty | hylix | flat | 1024 | +0 |
| baseline → final | empty-zero | hylix | flat | 32 | +0 |
| baseline → final | scan-keys-all | hylix | flat | 32 | +0 |
| baseline → final | scan-keys-all | hylix | flat | 1024 | +0 |
| baseline → final | scan-keys-zero | hylix | flat | 32 | +0 |
| baseline → final | scan-keys-bounded | hylix | flat | 32 | +0 |
| baseline → final | scan-keys-after | hylix | flat | 32 | +0 |
| baseline → final | scan-keys-reversed | hylix | flat | 32 | +0 |
| baseline → final | scan-keys-empty | hylix | flat | 32 | +0 |
| baseline → final | scan-keys-bad-kind | hylix | flat | 32 | +0 |
| baseline → final | rows-all | hylix | flat | 32 | +0 |
| baseline → final | rows-all | hylix | flat | 1024 | +0 |
| baseline → final | rows-prefix | hylix | flat | 32 | +0 |
| baseline → final | rows-zero | hylix | flat | 32 | +0 |
| baseline → final | rows-filter | hylix | flat | 32 | +0 |
| baseline → final | rows-mapper-first | hylix | flat | 32 | +0 |
| baseline → final | rows-mapper-third | hylix | flat | 32 | +0 |
| baseline → final | rows-empty | hylix | flat | 32 | +0 |
| baseline → final | rows-bounded | hylix | flat | 32 | +0 |
| baseline → final | visit-all | hylix | flat | 32 | +0 |
| baseline → final | visit-all | hylix | flat | 1024 | +0 |
| baseline → final | visit-prefix | hylix | flat | 32 | +0 |
| baseline → final | visit-zero | hylix | flat | 32 | +0 |
| baseline → final | visit-filter | hylix | flat | 32 | +0 |
| baseline → final | visit-mapper-first | hylix | flat | 32 | +0 |
| baseline → final | visit-mapper-third | hylix | flat | 32 | +0 |
| baseline → final | visit-empty | hylix | flat | 32 | +0 |
| baseline → final | visit-bounded | hylix | flat | 32 | +0 |
| baseline → final | lookup-ordered | hylix | flat | 32 | +0 |
| baseline → final | lookup-prefix | hylix | flat | 32 | +0 |
| baseline → final | lookup-take | hylix | flat | 32 | +0 |
| baseline → final | lookup-zero | hylix | flat | 32 | +0 |
| baseline → final | lookup-filter | hylix | flat | 32 | +0 |
| baseline → final | lookup-error | hylix | flat | 32 | +0 |
| baseline → final | rows-hint-initial | hylix | flat | 32 | +0 |
| baseline → final | rows-hint-partial | hylix | flat | 32 | +0 |
| baseline → final | rows-hint-filter | hylix | flat | 32 | +0 |
| baseline → final | rows-hint-exhausted | hylix | flat | 32 | +0 |
| baseline → final | lookup-hint-initial | hylix | flat | 32 | +0 |
| baseline → final | lookup-hint-partial | hylix | flat | 32 | +0 |
| baseline → final | lookup-hint-filter | hylix | flat | 32 | +0 |
| baseline → final | lookup-hint-exhausted | hylix | flat | 32 | +0 |
| baseline → final | entries-hint-initial | hylix | flat | 32 | +0 |
| baseline → final | entries-hint-partial | hylix | flat | 32 | +0 |
| baseline → final | entries-hint-filter | hylix | flat | 32 | +0 |
| baseline → final | entries-hint-exhausted | hylix | flat | 32 | +0 |
| baseline → final | index-view | hylix | flat | 32 | +0 |
| baseline → final | query-view | hylix | flat | 32 | +0 |
| baseline → final | custom-query | hylix | flat | 32 | +0 |
| baseline → final | index-length | hylix | flat | 32 | +0 |
| baseline → final | index-length | hylix | flat | 1024 | +0 |
| baseline → final | index-length-zero | hylix | flat | 32 | +0 |
| baseline → final | index-empty | hylix | flat | 32 | +0 |
| baseline → final | index-empty | hylix | flat | 1024 | +0 |
| baseline → final | index-empty-zero | hylix | flat | 32 | +0 |
| baseline → final | index-first-hit | hylix | flat | 32 | +0 |
| baseline → final | index-first-miss | hylix | flat | 32 | +0 |
| baseline → final | index-first-name | hylix | flat | 32 | +0 |
| baseline → final | index-scan-score | hylix | flat | 32 | +0 |
| baseline → final | index-scan-score | hylix | flat | 1024 | +0 |
| baseline → final | index-scan-zero | hylix | flat | 32 | +0 |
| baseline → final | index-scan-country-after | hylix | flat | 32 | +0 |
| baseline → final | index-scan-text | hylix | flat | 32 | +0 |
| baseline → final | index-scan-bounds | hylix | flat | 32 | +0 |
| baseline → final | index-scan-empty | hylix | flat | 32 | +0 |
| baseline → final | entries-score | hylix | flat | 32 | +0 |
| baseline → final | entries-score | hylix | flat | 1024 | +0 |
| baseline → final | entries-zero | hylix | flat | 32 | +0 |
| baseline → final | entries-country-after | hylix | flat | 32 | +0 |
| baseline → final | entries-text | hylix | flat | 32 | +0 |
| baseline → final | entries-bounds | hylix | flat | 32 | +0 |
| baseline → final | entries-empty | hylix | flat | 32 | +0 |
| baseline → final | index-rows-score | hylix | flat | 32 | +0 |
| baseline → final | index-rows-score | hylix | flat | 1024 | +0 |
| baseline → final | index-rows-zero | hylix | flat | 32 | +0 |
| baseline → final | index-rows-country-after | hylix | flat | 32 | +0 |
| baseline → final | index-rows-text | hylix | flat | 32 | +0 |
| baseline → final | index-rows-bounds | hylix | flat | 32 | +0 |
| baseline → final | index-rows-empty | hylix | flat | 32 | +0 |
| baseline → final | descending-tie-order | hylix | flat | 32 | +0 |
| baseline → final | composite-range | hylix | flat | 32 | +0 |
| baseline → final | insert-table-0 | hylix | flat | 32 | +0 |
| baseline → final | insert-table-0 | hylix | flat | 1024 | +0 |
| baseline → final | insert-table-1 | hylix | flat | 32 | +0 |
| baseline → final | insert-table-2 | hylix | flat | 32 | +0 |
| baseline → final | insert-table-2 | hylix | flat | 1024 | +0 |
| baseline → final | insert-table-3 | hylix | flat | 32 | +0 |
| baseline → final | insert-table-4 | hylix | flat | 32 | +0 |
| baseline → final | insert-table-10 | hylix | flat | 32 | +0 |
| baseline → final | insert-table-11 | hylix | flat | 32 | +0 |
| baseline → final | insert-four-minimum | hylix | flat | 32 | +0 |
| baseline → final | insert-duplicate | hylix | flat | 32 | +0 |
| baseline → final | insert-invalid-age | hylix | flat | 32 | +0 |
| baseline → final | insert-long-name | hylix | flat | 32 | +0 |
| baseline → final | insert-unique | hylix | flat | 32 | +0 |
| baseline → final | insert-sparse-absent | hylix | flat | 32 | +0 |
| baseline → final | insert-missing-parent | hylix | flat | 32 | +0 |
| baseline → final | insert-bad-canonical-null | hylix | flat | 32 | +0 |
| baseline → final | insert-self-reference | hylix | flat | 32 | +0 |
| baseline → final | replace-same | hylix | flat | 32 | +0 |
| baseline → final | replace-score-only | hylix | flat | 32 | +0 |
| baseline → final | replace-score-only | hylix | flat | 1024 | +0 |
| baseline → final | replace-all-indexes | hylix | flat | 32 | +0 |
| baseline → final | replace-missing | hylix | flat | 32 | +0 |
| baseline → final | replace-invalid | hylix | flat | 32 | +0 |
| baseline → final | upsert-same | hylix | flat | 32 | +0 |
| baseline → final | upsert-score-only | hylix | flat | 32 | +0 |
| baseline → final | upsert-score-only | hylix | flat | 1024 | +0 |
| baseline → final | upsert-all-indexes | hylix | flat | 32 | +0 |
| baseline → final | upsert-missing | hylix | flat | 32 | +0 |
| baseline → final | upsert-invalid | hylix | flat | 32 | +0 |
| baseline → final | update-same | hylix | flat | 32 | +0 |
| baseline → final | update-score-only | hylix | flat | 32 | +0 |
| baseline → final | update-score-only | hylix | flat | 1024 | +0 |
| baseline → final | update-all-indexes | hylix | flat | 32 | +0 |
| baseline → final | update-missing | hylix | flat | 32 | +0 |
| baseline → final | update-invalid | hylix | flat | 32 | +0 |
| baseline → final | update-factory-refusal | hylix | flat | 32 | +0 |
| baseline → final | replace-unique-refusal | hylix | flat | 32 | +0 |
| baseline → final | replace-sparse-absence | hylix | flat | 32 | +0 |
| baseline → final | replace-sparse-presence | hylix | flat | 32 | +0 |
| baseline → final | insert-batch-0 | hylix | flat | 32 | +0 |
| baseline → final | insert-batch-1 | hylix | flat | 32 | +0 |
| baseline → final | insert-batch-16 | hylix | flat | 32 | +0 |
| baseline → final | insert-batch-100 | hylix | flat | 32 | +0 |
| baseline → final | insert-batch-failure-0 | hylix | flat | 32 | +0 |
| baseline → final | insert-batch-failure-7 | hylix | flat | 32 | +0 |
| baseline → final | insert-batch-failure-15 | hylix | flat | 32 | +0 |
| baseline → final | insert-batch-suffix | hylix | flat | 32 | +0 |
| baseline → final | replace-batch-0 | hylix | flat | 32 | +0 |
| baseline → final | replace-batch-1 | hylix | flat | 32 | +0 |
| baseline → final | replace-batch-16 | hylix | flat | 32 | +0 |
| baseline → final | replace-batch-100 | hylix | flat | 32 | +0 |
| baseline → final | replace-batch-failure-0 | hylix | flat | 32 | +0 |
| baseline → final | replace-batch-failure-7 | hylix | flat | 32 | +0 |
| baseline → final | replace-batch-failure-15 | hylix | flat | 32 | +0 |
| baseline → final | replace-batch-suffix | hylix | flat | 32 | +0 |
| baseline → final | upsert-batch-0 | hylix | flat | 32 | +0 |
| baseline → final | upsert-batch-1 | hylix | flat | 32 | +0 |
| baseline → final | upsert-batch-16 | hylix | flat | 32 | +0 |
| baseline → final | upsert-batch-100 | hylix | flat | 32 | +0 |
| baseline → final | upsert-batch-failure-0 | hylix | flat | 32 | +0 |
| baseline → final | upsert-batch-failure-7 | hylix | flat | 32 | +0 |
| baseline → final | upsert-batch-failure-15 | hylix | flat | 32 | +0 |
| baseline → final | upsert-batch-suffix | hylix | flat | 32 | +0 |
| baseline → final | atomic-success | hylix | flat | 32 | +0 |
| baseline → final | atomic-late-refusal | hylix | flat | 32 | +0 |
| baseline → final | atomic-explicit-trap | hylix | flat | 32 | +0 |
| baseline → final | atomic-factory-trap | hylix | flat | 32 | +0 |
| baseline → final | remove-existing | hylix | flat | 32 | +0 |
| baseline → final | remove-existing | hylix | flat | 1024 | +0 |
| baseline → final | remove-missing | hylix | flat | 32 | +0 |
| baseline → final | remove-effects-existing | hylix | flat | 32 | +0 |
| baseline → final | remove-effects-existing | hylix | flat | 1024 | +0 |
| baseline → final | remove-effects-missing | hylix | flat | 32 | +0 |
| baseline → final | remove-many-two | hylix | flat | 32 | +0 |
| baseline → final | remove-many-duplicates | hylix | flat | 32 | +0 |
| baseline → final | remove-many-missing | hylix | flat | 32 | +0 |
| baseline → final | clear-table | hylix | flat | 32 | +0 |
| baseline → final | clear-table | hylix | flat | 1024 | +0 |
| baseline → final | clear-table-empty | hylix | flat | 32 | +0 |
| baseline → final | clear-table-zero-rows | hylix | flat | 32 | +0 |
| baseline → final | clear-table-zero-edges | hylix | flat | 32 | +0 |
| baseline → final | clear-table-zero-bytes | hylix | flat | 32 | +0 |
| baseline → final | clear-table-bound-rows | hylix | flat | 32 | +0 |
| baseline → final | clear-table-bound-bytes | hylix | flat | 32 | +0 |
| baseline → final | clear-all | hylix | flat | 32 | +0 |
| baseline → final | clear-all | hylix | flat | 1024 | +0 |
| baseline → final | clear-all-empty | hylix | flat | 32 | +0 |
| baseline → final | clear-all-zero-rows | hylix | flat | 32 | +0 |
| baseline → final | clear-all-zero-bytes | hylix | flat | 32 | +0 |
| baseline → final | clear-all-bound-rows | hylix | flat | 32 | +0 |
| baseline → final | clear-all-bound-bytes | hylix | flat | 32 | +0 |
| baseline → final | relationship-cascade | hylix | flat | 32 | +0 |
| baseline → final | relationship-restrict | hylix | flat | 32 | +0 |
| baseline → final | relationship-null | hylix | flat | 32 | +0 |
| baseline → final | relationship-null-conflict | hylix | flat | 32 | +0 |
| baseline → final | relationship-null-grouped | hylix | flat | 32 | +0 |
| baseline → final | relationship-null-alias | hylix | flat | 32 | +0 |
| baseline → final | relationship-cascade-bound-rows | hylix | flat | 32 | +0 |
| baseline → final | relationship-cascade-bound-edges | hylix | flat | 32 | +0 |
| baseline → final | relationship-cascade-bound-bytes | hylix | flat | 32 | +0 |
| baseline → final | relationship-cycle-diamond | hylix | flat | 32 | +0 |
| baseline → final | bind-full-world | hylix | flat | 32 | +0 |
| baseline → final | create-attach-bind | hylix | flat | 32 | +0 |
| baseline → final | planner-empty | hylix | flat | 32 | +0 |
| baseline → final | planner-cascade | hylix | flat | 32 | +0 |
| baseline → final | planner-restrict | hylix | flat | 32 | +0 |
| baseline → final | planner-null | hylix | flat | 32 | +0 |
| baseline → final | plan-accessors-empty | hylix | flat | 32 | +0 |
| baseline → final | plan-accessors-cascade | hylix | flat | 32 | +0 |
| baseline → final | plan-accessors-restrict | hylix | flat | 32 | +0 |
| baseline → final | plan-accessors-null | hylix | flat | 32 | +0 |
| baseline → final | text-empty | hylix | flat | 32 | +0 |
| baseline → final | text-valid | hylix | flat | 32 | +0 |
| baseline → final | text-utf8-full | hylix | flat | 32 | +0 |
| baseline → final | text-overlength | hylix | flat | 32 | +0 |
| baseline → final | key-codec | hylix | flat | 32 | +0 |
| baseline → final | owning-projected | hylix | flat | 32 | +0 |
| baseline → final | owning-body | hylix | flat | 32 | +0 |
| baseline → final | owning-contains | hylix | flat | 32 | +0 |
| baseline → final | owning-replace | hylix | flat | 32 | +0 |
| baseline → final | component-primary-empty | hylix | flat | 32 | +0 |
| baseline → final | component-primary | hylix | flat | 32 | +0 |
| baseline → final | component-primary | hylix | flat | 1024 | +0 |
| baseline → final | component-composed-five-empty | hylix | flat | 32 | +0 |
| baseline → final | component-composed-five | hylix | flat | 32 | +0 |
| baseline → final | component-composed-five | hylix | flat | 1024 | +0 |
| baseline → final | component-validation | hylix | flat | 32 | +0 |
| baseline → final | component-projections | hylix | flat | 32 | +0 |
| baseline → final | component-index-0-empty | hylix | flat | 32 | +0 |
| baseline → final | component-index-0 | hylix | flat | 32 | +0 |
| baseline → final | component-index-0 | hylix | flat | 1024 | +0 |
| baseline → final | component-index-1-empty | hylix | flat | 32 | +0 |
| baseline → final | component-index-1 | hylix | flat | 32 | +0 |
| baseline → final | component-index-1 | hylix | flat | 1024 | +0 |
| baseline → final | component-index-2-empty | hylix | flat | 32 | +0 |
| baseline → final | component-index-2 | hylix | flat | 32 | +0 |
| baseline → final | component-index-2 | hylix | flat | 1024 | +0 |
| baseline → final | component-index-3-empty | hylix | flat | 32 | +0 |
| baseline → final | component-index-3 | hylix | flat | 32 | +0 |
| baseline → final | component-index-3 | hylix | flat | 1024 | +0 |
| baseline → final | component-unique-map | hylix | flat | 32 | +0 |
| baseline → final | component-unique-set | hylix | flat | 32 | +0 |
| baseline → final | component-sorted-build | hylix | flat | 32 | +0 |
| baseline → final | migration-12 | hylix | flat | 32 | +0 |
| baseline → final | migration-20 | hylix | flat | 32 | +0 |
| baseline → final | migration-20 | hylix | flat | 1024 | +0 |
| baseline → final | migration-21 | hylix | flat | 32 | +0 |
| baseline → final | migration-21 | hylix | flat | 1024 | +0 |
| baseline → final | migration-22 | hylix | flat | 32 | +0 |
| baseline → final | migration-22 | hylix | flat | 1024 | +0 |
| baseline → final | migration-23 | hylix | flat | 32 | +0 |
| baseline → final | migration-24 | hylix | flat | 32 | +0 |
| baseline → final | migration-24 | hylix | flat | 1024 | +0 |
| baseline → final | migration-26 | hylix | flat | 32 | +0 |
| baseline → final | migration-bad-final-parent | hylix | flat | 32 | +0 |
| baseline → final | migration-bad-final-parent | hylix | flat | 1024 | +0 |
| baseline → final | migration-late-trap | hylix | flat | 32 | +0 |
| baseline → final | migration-late-trap | hylix | flat | 1024 | +0 |
| baseline → final | migration-mapper-refusal | hylix | flat | 32 | +0 |
| baseline → final | migration-mapper-refusal | hylix | flat | 1024 | +0 |
| baseline → final | remove-missing-tiny-byte-budget | hylix | flat | 32 | +0 |
| baseline → final | remove-present-tiny-byte-budget | hylix | flat | 32 | +0 |
| baseline → final | remove-effects-missing-tiny-byte-budget | hylix | flat | 32 | +0 |
| baseline → final | remove-effects-present-tiny-byte-budget | hylix | flat | 32 | +0 |
| baseline → final | frame-hit | minima | reference | 32 | +0 |
| baseline → final | frame-hit | minima | reference | 1024 | +0 |
| baseline → final | read-empty-hit | minima | reference | 32 | +0 |
| baseline → final | read-empty-hit | minima | reference | 1024 | +0 |
| baseline → final | db-with-row-hit | minima | reference | 32 | +0 |
| baseline → final | db-with-row-hit | minima | reference | 1024 | +0 |
| baseline → final | db-with-row-miss | minima | reference | 32 | +0 |
| baseline → final | table-with-row-hit | minima | reference | 32 | +0 |
| baseline → final | table-with-row-hit | minima | reference | 1024 | +0 |
| baseline → final | table-with-row-miss | minima | reference | 32 | +0 |
| baseline → final | db-contains-hit | minima | reference | 32 | +0 |
| baseline → final | db-contains-hit | minima | reference | 1024 | +0 |
| baseline → final | db-contains-miss | minima | reference | 32 | +0 |
| baseline → final | table-contains-hit | minima | reference | 32 | +0 |
| baseline → final | table-contains-hit | minima | reference | 1024 | +0 |
| baseline → final | table-contains-miss | minima | reference | 32 | +0 |
| baseline → final | length-nonempty | minima | reference | 32 | +0 |
| baseline → final | length-nonempty | minima | reference | 1024 | +0 |
| baseline → final | length-zero | minima | reference | 32 | +0 |
| baseline → final | empty-nonempty | minima | reference | 32 | +0 |
| baseline → final | empty-nonempty | minima | reference | 1024 | +0 |
| baseline → final | empty-zero | minima | reference | 32 | +0 |
| baseline → final | scan-keys-all | minima | reference | 32 | +0 |
| baseline → final | scan-keys-all | minima | reference | 1024 | +0 |
| baseline → final | scan-keys-zero | minima | reference | 32 | +0 |
| baseline → final | scan-keys-bounded | minima | reference | 32 | +0 |
| baseline → final | scan-keys-after | minima | reference | 32 | +0 |
| baseline → final | scan-keys-reversed | minima | reference | 32 | +0 |
| baseline → final | scan-keys-empty | minima | reference | 32 | +0 |
| baseline → final | scan-keys-bad-kind | minima | reference | 32 | +0 |
| baseline → final | rows-all | minima | reference | 32 | +0 |
| baseline → final | rows-all | minima | reference | 1024 | +0 |
| baseline → final | rows-prefix | minima | reference | 32 | +0 |
| baseline → final | rows-zero | minima | reference | 32 | +0 |
| baseline → final | rows-filter | minima | reference | 32 | +0 |
| baseline → final | rows-mapper-first | minima | reference | 32 | +0 |
| baseline → final | rows-mapper-third | minima | reference | 32 | +0 |
| baseline → final | rows-empty | minima | reference | 32 | +0 |
| baseline → final | rows-bounded | minima | reference | 32 | +0 |
| baseline → final | visit-all | minima | reference | 32 | +0 |
| baseline → final | visit-all | minima | reference | 1024 | +0 |
| baseline → final | visit-prefix | minima | reference | 32 | +0 |
| baseline → final | visit-zero | minima | reference | 32 | +0 |
| baseline → final | visit-filter | minima | reference | 32 | +0 |
| baseline → final | visit-mapper-first | minima | reference | 32 | +0 |
| baseline → final | visit-mapper-third | minima | reference | 32 | +0 |
| baseline → final | visit-empty | minima | reference | 32 | +0 |
| baseline → final | visit-bounded | minima | reference | 32 | +0 |
| baseline → final | lookup-ordered | minima | reference | 32 | +0 |
| baseline → final | lookup-prefix | minima | reference | 32 | +0 |
| baseline → final | lookup-take | minima | reference | 32 | +0 |
| baseline → final | lookup-zero | minima | reference | 32 | +0 |
| baseline → final | lookup-filter | minima | reference | 32 | +0 |
| baseline → final | lookup-error | minima | reference | 32 | +0 |
| baseline → final | rows-hint-initial | minima | reference | 32 | +0 |
| baseline → final | rows-hint-partial | minima | reference | 32 | +0 |
| baseline → final | rows-hint-filter | minima | reference | 32 | +0 |
| baseline → final | rows-hint-exhausted | minima | reference | 32 | +0 |
| baseline → final | lookup-hint-initial | minima | reference | 32 | +0 |
| baseline → final | lookup-hint-partial | minima | reference | 32 | +0 |
| baseline → final | lookup-hint-filter | minima | reference | 32 | +0 |
| baseline → final | lookup-hint-exhausted | minima | reference | 32 | +0 |
| baseline → final | entries-hint-initial | minima | reference | 32 | +0 |
| baseline → final | entries-hint-partial | minima | reference | 32 | +0 |
| baseline → final | entries-hint-filter | minima | reference | 32 | +0 |
| baseline → final | entries-hint-exhausted | minima | reference | 32 | +0 |
| baseline → final | index-view | minima | reference | 32 | +0 |
| baseline → final | query-view | minima | reference | 32 | +0 |
| baseline → final | custom-query | minima | reference | 32 | +0 |
| baseline → final | index-length | minima | reference | 32 | +0 |
| baseline → final | index-length | minima | reference | 1024 | +0 |
| baseline → final | index-length-zero | minima | reference | 32 | +0 |
| baseline → final | index-empty | minima | reference | 32 | +0 |
| baseline → final | index-empty | minima | reference | 1024 | +0 |
| baseline → final | index-empty-zero | minima | reference | 32 | +0 |
| baseline → final | index-first-hit | minima | reference | 32 | +0 |
| baseline → final | index-first-miss | minima | reference | 32 | +0 |
| baseline → final | index-first-name | minima | reference | 32 | +0 |
| baseline → final | index-scan-score | minima | reference | 32 | +0 |
| baseline → final | index-scan-score | minima | reference | 1024 | +0 |
| baseline → final | index-scan-zero | minima | reference | 32 | +0 |
| baseline → final | index-scan-country-after | minima | reference | 32 | +0 |
| baseline → final | index-scan-text | minima | reference | 32 | +0 |
| baseline → final | index-scan-bounds | minima | reference | 32 | +0 |
| baseline → final | index-scan-empty | minima | reference | 32 | +0 |
| baseline → final | entries-score | minima | reference | 32 | +0 |
| baseline → final | entries-score | minima | reference | 1024 | +0 |
| baseline → final | entries-zero | minima | reference | 32 | +0 |
| baseline → final | entries-country-after | minima | reference | 32 | +0 |
| baseline → final | entries-text | minima | reference | 32 | +0 |
| baseline → final | entries-bounds | minima | reference | 32 | +0 |
| baseline → final | entries-empty | minima | reference | 32 | +0 |
| baseline → final | index-rows-score | minima | reference | 32 | +0 |
| baseline → final | index-rows-score | minima | reference | 1024 | +0 |
| baseline → final | index-rows-zero | minima | reference | 32 | +0 |
| baseline → final | index-rows-country-after | minima | reference | 32 | +0 |
| baseline → final | index-rows-text | minima | reference | 32 | +0 |
| baseline → final | index-rows-bounds | minima | reference | 32 | +0 |
| baseline → final | index-rows-empty | minima | reference | 32 | +0 |
| baseline → final | descending-tie-order | minima | reference | 32 | +0 |
| baseline → final | composite-range | minima | reference | 32 | +0 |
| baseline → final | insert-table-0 | minima | reference | 32 | +0 |
| baseline → final | insert-table-0 | minima | reference | 1024 | +0 |
| baseline → final | insert-table-1 | minima | reference | 32 | +0 |
| baseline → final | insert-table-2 | minima | reference | 32 | +0 |
| baseline → final | insert-table-2 | minima | reference | 1024 | +0 |
| baseline → final | insert-table-3 | minima | reference | 32 | +0 |
| baseline → final | insert-table-4 | minima | reference | 32 | +0 |
| baseline → final | insert-table-10 | minima | reference | 32 | +0 |
| baseline → final | insert-table-11 | minima | reference | 32 | +0 |
| baseline → final | insert-four-minimum | minima | reference | 32 | +0 |
| baseline → final | insert-duplicate | minima | reference | 32 | +0 |
| baseline → final | insert-invalid-age | minima | reference | 32 | +0 |
| baseline → final | insert-long-name | minima | reference | 32 | +0 |
| baseline → final | insert-unique | minima | reference | 32 | +0 |
| baseline → final | insert-sparse-absent | minima | reference | 32 | +0 |
| baseline → final | insert-missing-parent | minima | reference | 32 | +0 |
| baseline → final | insert-bad-canonical-null | minima | reference | 32 | +0 |
| baseline → final | insert-self-reference | minima | reference | 32 | +0 |
| baseline → final | replace-same | minima | reference | 32 | +0 |
| baseline → final | replace-score-only | minima | reference | 32 | +0 |
| baseline → final | replace-score-only | minima | reference | 1024 | +0 |
| baseline → final | replace-all-indexes | minima | reference | 32 | +0 |
| baseline → final | replace-missing | minima | reference | 32 | +0 |
| baseline → final | replace-invalid | minima | reference | 32 | +0 |
| baseline → final | upsert-same | minima | reference | 32 | +0 |
| baseline → final | upsert-score-only | minima | reference | 32 | +0 |
| baseline → final | upsert-score-only | minima | reference | 1024 | +0 |
| baseline → final | upsert-all-indexes | minima | reference | 32 | +0 |
| baseline → final | upsert-missing | minima | reference | 32 | +0 |
| baseline → final | upsert-invalid | minima | reference | 32 | +0 |
| baseline → final | update-same | minima | reference | 32 | +0 |
| baseline → final | update-score-only | minima | reference | 32 | +0 |
| baseline → final | update-score-only | minima | reference | 1024 | +0 |
| baseline → final | update-all-indexes | minima | reference | 32 | +0 |
| baseline → final | update-missing | minima | reference | 32 | +0 |
| baseline → final | update-invalid | minima | reference | 32 | +0 |
| baseline → final | update-factory-refusal | minima | reference | 32 | +0 |
| baseline → final | replace-unique-refusal | minima | reference | 32 | +0 |
| baseline → final | replace-sparse-absence | minima | reference | 32 | +0 |
| baseline → final | replace-sparse-presence | minima | reference | 32 | +0 |
| baseline → final | insert-batch-0 | minima | reference | 32 | +0 |
| baseline → final | insert-batch-1 | minima | reference | 32 | +0 |
| baseline → final | insert-batch-16 | minima | reference | 32 | +0 |
| baseline → final | insert-batch-100 | minima | reference | 32 | +0 |
| baseline → final | insert-batch-failure-0 | minima | reference | 32 | +0 |
| baseline → final | insert-batch-failure-7 | minima | reference | 32 | +0 |
| baseline → final | insert-batch-failure-15 | minima | reference | 32 | +0 |
| baseline → final | insert-batch-suffix | minima | reference | 32 | +0 |
| baseline → final | replace-batch-0 | minima | reference | 32 | +0 |
| baseline → final | replace-batch-1 | minima | reference | 32 | +0 |
| baseline → final | replace-batch-16 | minima | reference | 32 | +0 |
| baseline → final | replace-batch-100 | minima | reference | 32 | +0 |
| baseline → final | replace-batch-failure-0 | minima | reference | 32 | +0 |
| baseline → final | replace-batch-failure-7 | minima | reference | 32 | +0 |
| baseline → final | replace-batch-failure-15 | minima | reference | 32 | +0 |
| baseline → final | replace-batch-suffix | minima | reference | 32 | +0 |
| baseline → final | upsert-batch-0 | minima | reference | 32 | +0 |
| baseline → final | upsert-batch-1 | minima | reference | 32 | +0 |
| baseline → final | upsert-batch-16 | minima | reference | 32 | +0 |
| baseline → final | upsert-batch-100 | minima | reference | 32 | +0 |
| baseline → final | upsert-batch-failure-0 | minima | reference | 32 | +0 |
| baseline → final | upsert-batch-failure-7 | minima | reference | 32 | +0 |
| baseline → final | upsert-batch-failure-15 | minima | reference | 32 | +0 |
| baseline → final | upsert-batch-suffix | minima | reference | 32 | +0 |
| baseline → final | atomic-success | minima | reference | 32 | +0 |
| baseline → final | atomic-late-refusal | minima | reference | 32 | +0 |
| baseline → final | atomic-explicit-trap | minima | reference | 32 | +0 |
| baseline → final | atomic-factory-trap | minima | reference | 32 | +0 |
| baseline → final | remove-existing | minima | reference | 32 | +0 |
| baseline → final | remove-existing | minima | reference | 1024 | +0 |
| baseline → final | remove-missing | minima | reference | 32 | +0 |
| baseline → final | remove-effects-existing | minima | reference | 32 | +0 |
| baseline → final | remove-effects-existing | minima | reference | 1024 | +0 |
| baseline → final | remove-effects-missing | minima | reference | 32 | +0 |
| baseline → final | remove-many-two | minima | reference | 32 | +0 |
| baseline → final | remove-many-duplicates | minima | reference | 32 | +0 |
| baseline → final | remove-many-missing | minima | reference | 32 | +0 |
| baseline → final | clear-table | minima | reference | 32 | +0 |
| baseline → final | clear-table | minima | reference | 1024 | +0 |
| baseline → final | clear-table-empty | minima | reference | 32 | +0 |
| baseline → final | clear-table-zero-rows | minima | reference | 32 | +0 |
| baseline → final | clear-table-zero-edges | minima | reference | 32 | +0 |
| baseline → final | clear-table-zero-bytes | minima | reference | 32 | +0 |
| baseline → final | clear-table-bound-rows | minima | reference | 32 | +0 |
| baseline → final | clear-table-bound-bytes | minima | reference | 32 | +0 |
| baseline → final | clear-all | minima | reference | 32 | +0 |
| baseline → final | clear-all | minima | reference | 1024 | +0 |
| baseline → final | clear-all-empty | minima | reference | 32 | +0 |
| baseline → final | clear-all-zero-rows | minima | reference | 32 | +0 |
| baseline → final | clear-all-zero-bytes | minima | reference | 32 | +0 |
| baseline → final | clear-all-bound-rows | minima | reference | 32 | +0 |
| baseline → final | clear-all-bound-bytes | minima | reference | 32 | +0 |
| baseline → final | relationship-cascade | minima | reference | 32 | +0 |
| baseline → final | relationship-restrict | minima | reference | 32 | +0 |
| baseline → final | relationship-null | minima | reference | 32 | +0 |
| baseline → final | relationship-null-conflict | minima | reference | 32 | +0 |
| baseline → final | relationship-null-grouped | minima | reference | 32 | +0 |
| baseline → final | relationship-null-alias | minima | reference | 32 | +0 |
| baseline → final | relationship-cascade-bound-rows | minima | reference | 32 | +0 |
| baseline → final | relationship-cascade-bound-edges | minima | reference | 32 | +0 |
| baseline → final | relationship-cascade-bound-bytes | minima | reference | 32 | +0 |
| baseline → final | relationship-cycle-diamond | minima | reference | 32 | +0 |
| baseline → final | bind-full-world | minima | reference | 32 | +0 |
| baseline → final | create-attach-bind | minima | reference | 32 | +0 |
| baseline → final | minima-root | minima | reference | 32 | +0 |
| baseline → final | minima-resource-construction | minima | reference | 32 | +0 |
| baseline → final | planner-empty | minima | reference | 32 | +0 |
| baseline → final | planner-cascade | minima | reference | 32 | +0 |
| baseline → final | planner-restrict | minima | reference | 32 | +0 |
| baseline → final | planner-null | minima | reference | 32 | +0 |
| baseline → final | plan-accessors-empty | minima | reference | 32 | +0 |
| baseline → final | plan-accessors-cascade | minima | reference | 32 | +0 |
| baseline → final | plan-accessors-restrict | minima | reference | 32 | +0 |
| baseline → final | plan-accessors-null | minima | reference | 32 | +0 |
| baseline → final | text-empty | minima | reference | 32 | +0 |
| baseline → final | text-valid | minima | reference | 32 | +0 |
| baseline → final | text-utf8-full | minima | reference | 32 | +0 |
| baseline → final | text-overlength | minima | reference | 32 | +0 |
| baseline → final | key-codec | minima | reference | 32 | +0 |
| baseline → final | component-primary-empty | minima | reference | 32 | +0 |
| baseline → final | component-primary | minima | reference | 32 | +0 |
| baseline → final | component-primary | minima | reference | 1024 | +0 |
| baseline → final | component-composed-five-empty | minima | reference | 32 | +0 |
| baseline → final | component-composed-five | minima | reference | 32 | +0 |
| baseline → final | component-composed-five | minima | reference | 1024 | +0 |
| baseline → final | component-validation | minima | reference | 32 | +0 |
| baseline → final | component-projections | minima | reference | 32 | +0 |
| baseline → final | component-index-0-empty | minima | reference | 32 | +0 |
| baseline → final | component-index-0 | minima | reference | 32 | +0 |
| baseline → final | component-index-0 | minima | reference | 1024 | +0 |
| baseline → final | component-index-1-empty | minima | reference | 32 | +0 |
| baseline → final | component-index-1 | minima | reference | 32 | +0 |
| baseline → final | component-index-1 | minima | reference | 1024 | +0 |
| baseline → final | component-index-2-empty | minima | reference | 32 | +0 |
| baseline → final | component-index-2 | minima | reference | 32 | +0 |
| baseline → final | component-index-2 | minima | reference | 1024 | +0 |
| baseline → final | component-index-3-empty | minima | reference | 32 | +0 |
| baseline → final | component-index-3 | minima | reference | 32 | +0 |
| baseline → final | component-index-3 | minima | reference | 1024 | +0 |
| baseline → final | component-unique-map | minima | reference | 32 | +0 |
| baseline → final | component-unique-set | minima | reference | 32 | +0 |
| baseline → final | component-sorted-build | minima | reference | 32 | +0 |
| baseline → final | component-grouped-read | minima | reference | 32 | +0 |
| baseline → final | migration-20 | minima | reference | 32 | +0 |
| baseline → final | migration-20 | minima | reference | 1024 | +0 |
| baseline → final | migration-21 | minima | reference | 32 | +0 |
| baseline → final | migration-21 | minima | reference | 1024 | +0 |
| baseline → final | migration-22 | minima | reference | 32 | +0 |
| baseline → final | migration-22 | minima | reference | 1024 | +0 |
| baseline → final | migration-23 | minima | reference | 32 | +0 |
| baseline → final | migration-24 | minima | reference | 32 | +0 |
| baseline → final | migration-24 | minima | reference | 1024 | +0 |
| baseline → final | migration-26 | minima | reference | 32 | +0 |
| baseline → final | migration-bad-final-parent | minima | reference | 32 | +0 |
| baseline → final | migration-bad-final-parent | minima | reference | 1024 | +0 |
| baseline → final | migration-late-trap | minima | reference | 32 | +0 |
| baseline → final | migration-late-trap | minima | reference | 1024 | +0 |
| baseline → final | migration-mapper-refusal | minima | reference | 32 | +0 |
| baseline → final | migration-mapper-refusal | minima | reference | 1024 | +0 |
| baseline → final | remove-missing-tiny-byte-budget | minima | reference | 32 | +0 |
| baseline → final | remove-present-tiny-byte-budget | minima | reference | 32 | +0 |
| baseline → final | remove-effects-missing-tiny-byte-budget | minima | reference | 32 | +0 |
| baseline → final | remove-effects-present-tiny-byte-budget | minima | reference | 32 | +0 |
| baseline → final | frame-hit | minima | flat | 32 | +0 |
| baseline → final | frame-hit | minima | flat | 1024 | +0 |
| baseline → final | read-empty-hit | minima | flat | 32 | +0 |
| baseline → final | read-empty-hit | minima | flat | 1024 | +0 |
| baseline → final | db-with-row-hit | minima | flat | 32 | +0 |
| baseline → final | db-with-row-hit | minima | flat | 1024 | +0 |
| baseline → final | db-with-row-miss | minima | flat | 32 | +0 |
| baseline → final | table-with-row-hit | minima | flat | 32 | +0 |
| baseline → final | table-with-row-hit | minima | flat | 1024 | +0 |
| baseline → final | table-with-row-miss | minima | flat | 32 | +0 |
| baseline → final | db-contains-hit | minima | flat | 32 | +0 |
| baseline → final | db-contains-hit | minima | flat | 1024 | +0 |
| baseline → final | db-contains-miss | minima | flat | 32 | +0 |
| baseline → final | table-contains-hit | minima | flat | 32 | +0 |
| baseline → final | table-contains-hit | minima | flat | 1024 | +0 |
| baseline → final | table-contains-miss | minima | flat | 32 | +0 |
| baseline → final | length-nonempty | minima | flat | 32 | +0 |
| baseline → final | length-nonempty | minima | flat | 1024 | +0 |
| baseline → final | length-zero | minima | flat | 32 | +0 |
| baseline → final | empty-nonempty | minima | flat | 32 | +0 |
| baseline → final | empty-nonempty | minima | flat | 1024 | +0 |
| baseline → final | empty-zero | minima | flat | 32 | +0 |
| baseline → final | scan-keys-all | minima | flat | 32 | +0 |
| baseline → final | scan-keys-all | minima | flat | 1024 | +0 |
| baseline → final | scan-keys-zero | minima | flat | 32 | +0 |
| baseline → final | scan-keys-bounded | minima | flat | 32 | +0 |
| baseline → final | scan-keys-after | minima | flat | 32 | +0 |
| baseline → final | scan-keys-reversed | minima | flat | 32 | +0 |
| baseline → final | scan-keys-empty | minima | flat | 32 | +0 |
| baseline → final | scan-keys-bad-kind | minima | flat | 32 | +0 |
| baseline → final | rows-all | minima | flat | 32 | +0 |
| baseline → final | rows-all | minima | flat | 1024 | +0 |
| baseline → final | rows-prefix | minima | flat | 32 | +0 |
| baseline → final | rows-zero | minima | flat | 32 | +0 |
| baseline → final | rows-filter | minima | flat | 32 | +0 |
| baseline → final | rows-mapper-first | minima | flat | 32 | +0 |
| baseline → final | rows-mapper-third | minima | flat | 32 | +0 |
| baseline → final | rows-empty | minima | flat | 32 | +0 |
| baseline → final | rows-bounded | minima | flat | 32 | +0 |
| baseline → final | visit-all | minima | flat | 32 | +0 |
| baseline → final | visit-all | minima | flat | 1024 | +0 |
| baseline → final | visit-prefix | minima | flat | 32 | +0 |
| baseline → final | visit-zero | minima | flat | 32 | +0 |
| baseline → final | visit-filter | minima | flat | 32 | +0 |
| baseline → final | visit-mapper-first | minima | flat | 32 | +0 |
| baseline → final | visit-mapper-third | minima | flat | 32 | +0 |
| baseline → final | visit-empty | minima | flat | 32 | +0 |
| baseline → final | visit-bounded | minima | flat | 32 | +0 |
| baseline → final | lookup-ordered | minima | flat | 32 | +0 |
| baseline → final | lookup-prefix | minima | flat | 32 | +0 |
| baseline → final | lookup-take | minima | flat | 32 | +0 |
| baseline → final | lookup-zero | minima | flat | 32 | +0 |
| baseline → final | lookup-filter | minima | flat | 32 | +0 |
| baseline → final | lookup-error | minima | flat | 32 | +0 |
| baseline → final | rows-hint-initial | minima | flat | 32 | +0 |
| baseline → final | rows-hint-partial | minima | flat | 32 | +0 |
| baseline → final | rows-hint-filter | minima | flat | 32 | +0 |
| baseline → final | rows-hint-exhausted | minima | flat | 32 | +0 |
| baseline → final | lookup-hint-initial | minima | flat | 32 | +0 |
| baseline → final | lookup-hint-partial | minima | flat | 32 | +0 |
| baseline → final | lookup-hint-filter | minima | flat | 32 | +0 |
| baseline → final | lookup-hint-exhausted | minima | flat | 32 | +0 |
| baseline → final | entries-hint-initial | minima | flat | 32 | +0 |
| baseline → final | entries-hint-partial | minima | flat | 32 | +0 |
| baseline → final | entries-hint-filter | minima | flat | 32 | +0 |
| baseline → final | entries-hint-exhausted | minima | flat | 32 | +0 |
| baseline → final | index-view | minima | flat | 32 | +0 |
| baseline → final | query-view | minima | flat | 32 | +0 |
| baseline → final | custom-query | minima | flat | 32 | +0 |
| baseline → final | index-length | minima | flat | 32 | +0 |
| baseline → final | index-length | minima | flat | 1024 | +0 |
| baseline → final | index-length-zero | minima | flat | 32 | +0 |
| baseline → final | index-empty | minima | flat | 32 | +0 |
| baseline → final | index-empty | minima | flat | 1024 | +0 |
| baseline → final | index-empty-zero | minima | flat | 32 | +0 |
| baseline → final | index-first-hit | minima | flat | 32 | +0 |
| baseline → final | index-first-miss | minima | flat | 32 | +0 |
| baseline → final | index-first-name | minima | flat | 32 | +0 |
| baseline → final | index-scan-score | minima | flat | 32 | +0 |
| baseline → final | index-scan-score | minima | flat | 1024 | +0 |
| baseline → final | index-scan-zero | minima | flat | 32 | +0 |
| baseline → final | index-scan-country-after | minima | flat | 32 | +0 |
| baseline → final | index-scan-text | minima | flat | 32 | +0 |
| baseline → final | index-scan-bounds | minima | flat | 32 | +0 |
| baseline → final | index-scan-empty | minima | flat | 32 | +0 |
| baseline → final | entries-score | minima | flat | 32 | +0 |
| baseline → final | entries-score | minima | flat | 1024 | +0 |
| baseline → final | entries-zero | minima | flat | 32 | +0 |
| baseline → final | entries-country-after | minima | flat | 32 | +0 |
| baseline → final | entries-text | minima | flat | 32 | +0 |
| baseline → final | entries-bounds | minima | flat | 32 | +0 |
| baseline → final | entries-empty | minima | flat | 32 | +0 |
| baseline → final | index-rows-score | minima | flat | 32 | +0 |
| baseline → final | index-rows-score | minima | flat | 1024 | +0 |
| baseline → final | index-rows-zero | minima | flat | 32 | +0 |
| baseline → final | index-rows-country-after | minima | flat | 32 | +0 |
| baseline → final | index-rows-text | minima | flat | 32 | +0 |
| baseline → final | index-rows-bounds | minima | flat | 32 | +0 |
| baseline → final | index-rows-empty | minima | flat | 32 | +0 |
| baseline → final | descending-tie-order | minima | flat | 32 | +0 |
| baseline → final | composite-range | minima | flat | 32 | +0 |
| baseline → final | insert-table-0 | minima | flat | 32 | +0 |
| baseline → final | insert-table-0 | minima | flat | 1024 | +0 |
| baseline → final | insert-table-1 | minima | flat | 32 | +0 |
| baseline → final | insert-table-2 | minima | flat | 32 | +0 |
| baseline → final | insert-table-2 | minima | flat | 1024 | +0 |
| baseline → final | insert-table-3 | minima | flat | 32 | +0 |
| baseline → final | insert-table-4 | minima | flat | 32 | +0 |
| baseline → final | insert-table-10 | minima | flat | 32 | +0 |
| baseline → final | insert-table-11 | minima | flat | 32 | +0 |
| baseline → final | insert-four-minimum | minima | flat | 32 | +0 |
| baseline → final | insert-duplicate | minima | flat | 32 | +0 |
| baseline → final | insert-invalid-age | minima | flat | 32 | +0 |
| baseline → final | insert-long-name | minima | flat | 32 | +0 |
| baseline → final | insert-unique | minima | flat | 32 | +0 |
| baseline → final | insert-sparse-absent | minima | flat | 32 | +0 |
| baseline → final | insert-missing-parent | minima | flat | 32 | +0 |
| baseline → final | insert-bad-canonical-null | minima | flat | 32 | +0 |
| baseline → final | insert-self-reference | minima | flat | 32 | +0 |
| baseline → final | replace-same | minima | flat | 32 | +0 |
| baseline → final | replace-score-only | minima | flat | 32 | +0 |
| baseline → final | replace-score-only | minima | flat | 1024 | +0 |
| baseline → final | replace-all-indexes | minima | flat | 32 | +0 |
| baseline → final | replace-missing | minima | flat | 32 | +0 |
| baseline → final | replace-invalid | minima | flat | 32 | +0 |
| baseline → final | upsert-same | minima | flat | 32 | +0 |
| baseline → final | upsert-score-only | minima | flat | 32 | +0 |
| baseline → final | upsert-score-only | minima | flat | 1024 | +0 |
| baseline → final | upsert-all-indexes | minima | flat | 32 | +0 |
| baseline → final | upsert-missing | minima | flat | 32 | +0 |
| baseline → final | upsert-invalid | minima | flat | 32 | +0 |
| baseline → final | update-same | minima | flat | 32 | +0 |
| baseline → final | update-score-only | minima | flat | 32 | +0 |
| baseline → final | update-score-only | minima | flat | 1024 | +0 |
| baseline → final | update-all-indexes | minima | flat | 32 | +0 |
| baseline → final | update-missing | minima | flat | 32 | +0 |
| baseline → final | update-invalid | minima | flat | 32 | +0 |
| baseline → final | update-factory-refusal | minima | flat | 32 | +0 |
| baseline → final | replace-unique-refusal | minima | flat | 32 | +0 |
| baseline → final | replace-sparse-absence | minima | flat | 32 | +0 |
| baseline → final | replace-sparse-presence | minima | flat | 32 | +0 |
| baseline → final | insert-batch-0 | minima | flat | 32 | +0 |
| baseline → final | insert-batch-1 | minima | flat | 32 | +0 |
| baseline → final | insert-batch-16 | minima | flat | 32 | +0 |
| baseline → final | insert-batch-100 | minima | flat | 32 | +0 |
| baseline → final | insert-batch-failure-0 | minima | flat | 32 | +0 |
| baseline → final | insert-batch-failure-7 | minima | flat | 32 | +0 |
| baseline → final | insert-batch-failure-15 | minima | flat | 32 | +0 |
| baseline → final | insert-batch-suffix | minima | flat | 32 | +0 |
| baseline → final | replace-batch-0 | minima | flat | 32 | +0 |
| baseline → final | replace-batch-1 | minima | flat | 32 | +0 |
| baseline → final | replace-batch-16 | minima | flat | 32 | +0 |
| baseline → final | replace-batch-100 | minima | flat | 32 | +0 |
| baseline → final | replace-batch-failure-0 | minima | flat | 32 | +0 |
| baseline → final | replace-batch-failure-7 | minima | flat | 32 | +0 |
| baseline → final | replace-batch-failure-15 | minima | flat | 32 | +0 |
| baseline → final | replace-batch-suffix | minima | flat | 32 | +0 |
| baseline → final | upsert-batch-0 | minima | flat | 32 | +0 |
| baseline → final | upsert-batch-1 | minima | flat | 32 | +0 |
| baseline → final | upsert-batch-16 | minima | flat | 32 | +0 |
| baseline → final | upsert-batch-100 | minima | flat | 32 | +0 |
| baseline → final | upsert-batch-failure-0 | minima | flat | 32 | +0 |
| baseline → final | upsert-batch-failure-7 | minima | flat | 32 | +0 |
| baseline → final | upsert-batch-failure-15 | minima | flat | 32 | +0 |
| baseline → final | upsert-batch-suffix | minima | flat | 32 | +0 |
| baseline → final | atomic-success | minima | flat | 32 | +0 |
| baseline → final | atomic-late-refusal | minima | flat | 32 | +0 |
| baseline → final | atomic-explicit-trap | minima | flat | 32 | +0 |
| baseline → final | atomic-factory-trap | minima | flat | 32 | +0 |
| baseline → final | remove-existing | minima | flat | 32 | +0 |
| baseline → final | remove-existing | minima | flat | 1024 | +0 |
| baseline → final | remove-missing | minima | flat | 32 | +0 |
| baseline → final | remove-effects-existing | minima | flat | 32 | +0 |
| baseline → final | remove-effects-existing | minima | flat | 1024 | +0 |
| baseline → final | remove-effects-missing | minima | flat | 32 | +0 |
| baseline → final | remove-many-two | minima | flat | 32 | +0 |
| baseline → final | remove-many-duplicates | minima | flat | 32 | +0 |
| baseline → final | remove-many-missing | minima | flat | 32 | +0 |
| baseline → final | clear-table | minima | flat | 32 | +0 |
| baseline → final | clear-table | minima | flat | 1024 | +0 |
| baseline → final | clear-table-empty | minima | flat | 32 | +0 |
| baseline → final | clear-table-zero-rows | minima | flat | 32 | +0 |
| baseline → final | clear-table-zero-edges | minima | flat | 32 | +0 |
| baseline → final | clear-table-zero-bytes | minima | flat | 32 | +0 |
| baseline → final | clear-table-bound-rows | minima | flat | 32 | +0 |
| baseline → final | clear-table-bound-bytes | minima | flat | 32 | +0 |
| baseline → final | clear-all | minima | flat | 32 | +0 |
| baseline → final | clear-all | minima | flat | 1024 | +0 |
| baseline → final | clear-all-empty | minima | flat | 32 | +0 |
| baseline → final | clear-all-zero-rows | minima | flat | 32 | +0 |
| baseline → final | clear-all-zero-bytes | minima | flat | 32 | +0 |
| baseline → final | clear-all-bound-rows | minima | flat | 32 | +0 |
| baseline → final | clear-all-bound-bytes | minima | flat | 32 | +0 |
| baseline → final | relationship-cascade | minima | flat | 32 | +0 |
| baseline → final | relationship-restrict | minima | flat | 32 | +0 |
| baseline → final | relationship-null | minima | flat | 32 | +0 |
| baseline → final | relationship-null-conflict | minima | flat | 32 | +0 |
| baseline → final | relationship-null-grouped | minima | flat | 32 | +0 |
| baseline → final | relationship-null-alias | minima | flat | 32 | +0 |
| baseline → final | relationship-cascade-bound-rows | minima | flat | 32 | +0 |
| baseline → final | relationship-cascade-bound-edges | minima | flat | 32 | +0 |
| baseline → final | relationship-cascade-bound-bytes | minima | flat | 32 | +0 |
| baseline → final | relationship-cycle-diamond | minima | flat | 32 | +0 |
| baseline → final | bind-full-world | minima | flat | 32 | +0 |
| baseline → final | create-attach-bind | minima | flat | 32 | +0 |
| baseline → final | minima-root | minima | flat | 32 | +0 |
| baseline → final | minima-resource-construction | minima | flat | 32 | +0 |
| baseline → final | planner-empty | minima | flat | 32 | +0 |
| baseline → final | planner-cascade | minima | flat | 32 | +0 |
| baseline → final | planner-restrict | minima | flat | 32 | +0 |
| baseline → final | planner-null | minima | flat | 32 | +0 |
| baseline → final | plan-accessors-empty | minima | flat | 32 | +0 |
| baseline → final | plan-accessors-cascade | minima | flat | 32 | +0 |
| baseline → final | plan-accessors-restrict | minima | flat | 32 | +0 |
| baseline → final | plan-accessors-null | minima | flat | 32 | +0 |
| baseline → final | text-empty | minima | flat | 32 | +0 |
| baseline → final | text-valid | minima | flat | 32 | +0 |
| baseline → final | text-utf8-full | minima | flat | 32 | +0 |
| baseline → final | text-overlength | minima | flat | 32 | +0 |
| baseline → final | key-codec | minima | flat | 32 | +0 |
| baseline → final | component-primary-empty | minima | flat | 32 | +0 |
| baseline → final | component-primary | minima | flat | 32 | +0 |
| baseline → final | component-primary | minima | flat | 1024 | +0 |
| baseline → final | component-composed-five-empty | minima | flat | 32 | +0 |
| baseline → final | component-composed-five | minima | flat | 32 | +0 |
| baseline → final | component-composed-five | minima | flat | 1024 | +0 |
| baseline → final | component-validation | minima | flat | 32 | +0 |
| baseline → final | component-projections | minima | flat | 32 | +0 |
| baseline → final | component-index-0-empty | minima | flat | 32 | +0 |
| baseline → final | component-index-0 | minima | flat | 32 | +0 |
| baseline → final | component-index-0 | minima | flat | 1024 | +0 |
| baseline → final | component-index-1-empty | minima | flat | 32 | +0 |
| baseline → final | component-index-1 | minima | flat | 32 | +0 |
| baseline → final | component-index-1 | minima | flat | 1024 | +0 |
| baseline → final | component-index-2-empty | minima | flat | 32 | +0 |
| baseline → final | component-index-2 | minima | flat | 32 | +0 |
| baseline → final | component-index-2 | minima | flat | 1024 | +0 |
| baseline → final | component-index-3-empty | minima | flat | 32 | +0 |
| baseline → final | component-index-3 | minima | flat | 32 | +0 |
| baseline → final | component-index-3 | minima | flat | 1024 | +0 |
| baseline → final | component-unique-map | minima | flat | 32 | +0 |
| baseline → final | component-unique-set | minima | flat | 32 | +0 |
| baseline → final | component-sorted-build | minima | flat | 32 | +0 |
| baseline → final | component-grouped-read | minima | flat | 32 | +0 |
| baseline → final | migration-20 | minima | flat | 32 | +0 |
| baseline → final | migration-20 | minima | flat | 1024 | +0 |
| baseline → final | migration-21 | minima | flat | 32 | +0 |
| baseline → final | migration-21 | minima | flat | 1024 | +0 |
| baseline → final | migration-22 | minima | flat | 32 | +0 |
| baseline → final | migration-22 | minima | flat | 1024 | +0 |
| baseline → final | migration-23 | minima | flat | 32 | +0 |
| baseline → final | migration-24 | minima | flat | 32 | +0 |
| baseline → final | migration-24 | minima | flat | 1024 | +0 |
| baseline → final | migration-26 | minima | flat | 32 | +0 |
| baseline → final | migration-bad-final-parent | minima | flat | 32 | +0 |
| baseline → final | migration-bad-final-parent | minima | flat | 1024 | +0 |
| baseline → final | migration-late-trap | minima | flat | 32 | +0 |
| baseline → final | migration-late-trap | minima | flat | 1024 | +0 |
| baseline → final | migration-mapper-refusal | minima | flat | 32 | +0 |
| baseline → final | migration-mapper-refusal | minima | flat | 1024 | +0 |
| baseline → final | remove-missing-tiny-byte-budget | minima | flat | 32 | +0 |
| baseline → final | remove-present-tiny-byte-budget | minima | flat | 32 | +0 |
| baseline → final | remove-effects-missing-tiny-byte-budget | minima | flat | 32 | +0 |
| baseline → final | remove-effects-present-tiny-byte-budget | minima | flat | 32 | +0 |
| baseline → optimized | frame-hit | nyxus | ashroot | 32 | +0 |
| baseline → optimized | frame-hit | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | read-empty-hit | nyxus | ashroot | 32 | +0 |
| baseline → optimized | read-empty-hit | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | db-with-row-hit | nyxus | ashroot | 32 | -2 |
| baseline → optimized | db-with-row-hit | nyxus | ashroot | 1024 | -2 |
| baseline → optimized | db-with-row-miss | nyxus | ashroot | 32 | -2 |
| baseline → optimized | table-with-row-hit | nyxus | ashroot | 32 | +0 |
| baseline → optimized | table-with-row-hit | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | table-with-row-miss | nyxus | ashroot | 32 | +0 |
| baseline → optimized | db-contains-hit | nyxus | ashroot | 32 | -2 |
| baseline → optimized | db-contains-hit | nyxus | ashroot | 1024 | -2 |
| baseline → optimized | db-contains-miss | nyxus | ashroot | 32 | -2 |
| baseline → optimized | table-contains-hit | nyxus | ashroot | 32 | +0 |
| baseline → optimized | table-contains-hit | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | table-contains-miss | nyxus | ashroot | 32 | +0 |
| baseline → optimized | length-nonempty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | length-nonempty | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | length-zero | nyxus | ashroot | 32 | +0 |
| baseline → optimized | empty-nonempty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | empty-nonempty | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | empty-zero | nyxus | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-all | nyxus | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-all | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | scan-keys-zero | nyxus | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-bounded | nyxus | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-after | nyxus | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-reversed | nyxus | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-empty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-bad-kind | nyxus | ashroot | 32 | +0 |
| baseline → optimized | rows-all | nyxus | ashroot | 32 | +0 |
| baseline → optimized | rows-all | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | rows-prefix | nyxus | ashroot | 32 | +0 |
| baseline → optimized | rows-zero | nyxus | ashroot | 32 | +0 |
| baseline → optimized | rows-filter | nyxus | ashroot | 32 | +0 |
| baseline → optimized | rows-mapper-first | nyxus | ashroot | 32 | +0 |
| baseline → optimized | rows-mapper-third | nyxus | ashroot | 32 | +0 |
| baseline → optimized | rows-empty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | rows-bounded | nyxus | ashroot | 32 | +0 |
| baseline → optimized | visit-all | nyxus | ashroot | 32 | +0 |
| baseline → optimized | visit-all | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | visit-prefix | nyxus | ashroot | 32 | +0 |
| baseline → optimized | visit-zero | nyxus | ashroot | 32 | +0 |
| baseline → optimized | visit-filter | nyxus | ashroot | 32 | +0 |
| baseline → optimized | visit-mapper-first | nyxus | ashroot | 32 | +0 |
| baseline → optimized | visit-mapper-third | nyxus | ashroot | 32 | +0 |
| baseline → optimized | visit-empty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | visit-bounded | nyxus | ashroot | 32 | +0 |
| baseline → optimized | lookup-ordered | nyxus | ashroot | 32 | +0 |
| baseline → optimized | lookup-prefix | nyxus | ashroot | 32 | +0 |
| baseline → optimized | lookup-take | nyxus | ashroot | 32 | +0 |
| baseline → optimized | lookup-zero | nyxus | ashroot | 32 | +0 |
| baseline → optimized | lookup-filter | nyxus | ashroot | 32 | +0 |
| baseline → optimized | lookup-error | nyxus | ashroot | 32 | +0 |
| baseline → optimized | rows-hint-initial | nyxus | ashroot | 32 | +0 |
| baseline → optimized | rows-hint-partial | nyxus | ashroot | 32 | +0 |
| baseline → optimized | rows-hint-filter | nyxus | ashroot | 32 | +0 |
| baseline → optimized | rows-hint-exhausted | nyxus | ashroot | 32 | +0 |
| baseline → optimized | lookup-hint-initial | nyxus | ashroot | 32 | +0 |
| baseline → optimized | lookup-hint-partial | nyxus | ashroot | 32 | +0 |
| baseline → optimized | lookup-hint-filter | nyxus | ashroot | 32 | +0 |
| baseline → optimized | lookup-hint-exhausted | nyxus | ashroot | 32 | +0 |
| baseline → optimized | entries-hint-initial | nyxus | ashroot | 32 | +0 |
| baseline → optimized | entries-hint-partial | nyxus | ashroot | 32 | +0 |
| baseline → optimized | entries-hint-filter | nyxus | ashroot | 32 | +0 |
| baseline → optimized | entries-hint-exhausted | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-view | nyxus | ashroot | 32 | +0 |
| baseline → optimized | query-view | nyxus | ashroot | 32 | +0 |
| baseline → optimized | custom-query | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-length | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-length | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | index-length-zero | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-empty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-empty | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | index-empty-zero | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-first-hit | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-first-miss | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-first-name | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-scan-score | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-scan-score | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | index-scan-zero | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-scan-country-after | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-scan-text | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-scan-bounds | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-scan-empty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | entries-score | nyxus | ashroot | 32 | +0 |
| baseline → optimized | entries-score | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | entries-zero | nyxus | ashroot | 32 | +0 |
| baseline → optimized | entries-country-after | nyxus | ashroot | 32 | +0 |
| baseline → optimized | entries-text | nyxus | ashroot | 32 | +0 |
| baseline → optimized | entries-bounds | nyxus | ashroot | 32 | +0 |
| baseline → optimized | entries-empty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-rows-score | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-rows-score | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | index-rows-zero | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-rows-country-after | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-rows-text | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-rows-bounds | nyxus | ashroot | 32 | +0 |
| baseline → optimized | index-rows-empty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | descending-tie-order | nyxus | ashroot | 32 | +0 |
| baseline → optimized | composite-range | nyxus | ashroot | 32 | +0 |
| baseline → optimized | insert-table-0 | nyxus | ashroot | 32 | -779 |
| baseline → optimized | insert-table-0 | nyxus | ashroot | 1024 | -1,153 |
| baseline → optimized | insert-table-1 | nyxus | ashroot | 32 | -828 |
| baseline → optimized | insert-table-2 | nyxus | ashroot | 32 | -1,067 |
| baseline → optimized | insert-table-2 | nyxus | ashroot | 1024 | -1,441 |
| baseline → optimized | insert-table-3 | nyxus | ashroot | 32 | -1,008 |
| baseline → optimized | insert-table-4 | nyxus | ashroot | 32 | -818 |
| baseline → optimized | insert-table-10 | nyxus | ashroot | 32 | -836 |
| baseline → optimized | insert-table-11 | nyxus | ashroot | 32 | -788 |
| baseline → optimized | insert-four-minimum | nyxus | ashroot | 32 | -1,067 |
| baseline → optimized | insert-duplicate | nyxus | ashroot | 32 | -35 |
| baseline → optimized | insert-invalid-age | nyxus | ashroot | 32 | -17 |
| baseline → optimized | insert-long-name | nyxus | ashroot | 32 | +0 |
| baseline → optimized | insert-unique | nyxus | ashroot | 32 | -33 |
| baseline → optimized | insert-sparse-absent | nyxus | ashroot | 32 | -822 |
| baseline → optimized | insert-missing-parent | nyxus | ashroot | 32 | -30 |
| baseline → optimized | insert-bad-canonical-null | nyxus | ashroot | 32 | -16 |
| baseline → optimized | insert-self-reference | nyxus | ashroot | 32 | +44 |
| baseline → optimized | replace-same | nyxus | ashroot | 32 | -1,013 |
| baseline → optimized | replace-score-only | nyxus | ashroot | 32 | -1,013 |
| baseline → optimized | replace-score-only | nyxus | ashroot | 1024 | -1,123 |
| baseline → optimized | replace-all-indexes | nyxus | ashroot | 32 | -1,013 |
| baseline → optimized | replace-missing | nyxus | ashroot | 32 | -82 |
| baseline → optimized | replace-invalid | nyxus | ashroot | 32 | -50 |
| baseline → optimized | upsert-same | nyxus | ashroot | 32 | -817 |
| baseline → optimized | upsert-score-only | nyxus | ashroot | 32 | -817 |
| baseline → optimized | upsert-score-only | nyxus | ashroot | 1024 | -941 |
| baseline → optimized | upsert-all-indexes | nyxus | ashroot | 32 | -817 |
| baseline → optimized | upsert-missing | nyxus | ashroot | 32 | -1,066 |
| baseline → optimized | upsert-invalid | nyxus | ashroot | 32 | -50 |
| baseline → optimized | update-same | nyxus | ashroot | 32 | -1,023 |
| baseline → optimized | update-score-only | nyxus | ashroot | 32 | -1,023 |
| baseline → optimized | update-score-only | nyxus | ashroot | 1024 | -1,137 |
| baseline → optimized | update-all-indexes | nyxus | ashroot | 32 | -1,023 |
| baseline → optimized | update-missing | nyxus | ashroot | 32 | -72 |
| baseline → optimized | update-invalid | nyxus | ashroot | 32 | -45 |
| baseline → optimized | update-factory-refusal | nyxus | ashroot | 32 | -43 |
| baseline → optimized | replace-unique-refusal | nyxus | ashroot | 32 | -16 |
| baseline → optimized | replace-sparse-absence | nyxus | ashroot | 32 | -744 |
| baseline → optimized | replace-sparse-presence | nyxus | ashroot | 32 | -823 |
| baseline → optimized | insert-batch-0 | nyxus | ashroot | 32 | +0 |
| baseline → optimized | insert-batch-1 | nyxus | ashroot | 32 | -1,061 |
| baseline → optimized | insert-batch-16 | nyxus | ashroot | 32 | -15,822 |
| baseline → optimized | insert-batch-100 | nyxus | ashroot | 32 | -113,299 |
| baseline → optimized | insert-batch-failure-0 | nyxus | ashroot | 32 | -68 |
| baseline → optimized | insert-batch-failure-7 | nyxus | ashroot | 32 | -6,816 |
| baseline → optimized | insert-batch-failure-15 | nyxus | ashroot | 32 | -14,942 |
| baseline → optimized | insert-batch-suffix | nyxus | ashroot | 32 | -6,764 |
| baseline → optimized | replace-batch-0 | nyxus | ashroot | 32 | +0 |
| baseline → optimized | replace-batch-1 | nyxus | ashroot | 32 | -823 |
| baseline → optimized | replace-batch-16 | nyxus | ashroot | 32 | -14,360 |
| baseline → optimized | replace-batch-100 | nyxus | ashroot | 32 | -97,039 |
| baseline → optimized | replace-batch-failure-0 | nyxus | ashroot | 32 | -64 |
| baseline → optimized | replace-batch-failure-7 | nyxus | ashroot | 32 | -6,207 |
| baseline → optimized | replace-batch-failure-15 | nyxus | ashroot | 32 | -13,490 |
| baseline → optimized | replace-batch-suffix | nyxus | ashroot | 32 | -6,159 |
| baseline → optimized | upsert-batch-0 | nyxus | ashroot | 32 | +0 |
| baseline → optimized | upsert-batch-1 | nyxus | ashroot | 32 | -1,062 |
| baseline → optimized | upsert-batch-16 | nyxus | ashroot | 32 | -15,838 |
| baseline → optimized | upsert-batch-100 | nyxus | ashroot | 32 | -113,399 |
| baseline → optimized | upsert-batch-failure-0 | nyxus | ashroot | 32 | -59 |
| baseline → optimized | upsert-batch-failure-7 | nyxus | ashroot | 32 | -6,202 |
| baseline → optimized | upsert-batch-failure-15 | nyxus | ashroot | 32 | -13,485 |
| baseline → optimized | upsert-batch-suffix | nyxus | ashroot | 32 | -6,771 |
| baseline → optimized | atomic-success | nyxus | ashroot | 32 | -1,947 |
| baseline → optimized | atomic-late-refusal | nyxus | ashroot | 32 | -1,104 |
| baseline → optimized | atomic-explicit-trap | nyxus | ashroot | 32 | -1,949 |
| baseline → optimized | atomic-factory-trap | nyxus | ashroot | 32 | -1,069 |
| baseline → optimized | remove-existing | nyxus | ashroot | 32 | -90,897 |
| baseline → optimized | remove-existing | nyxus | ashroot | 1024 | -91,145 |
| baseline → optimized | remove-missing | nyxus | ashroot | 32 | -152 |
| baseline → optimized | remove-effects-existing | nyxus | ashroot | 32 | -90,897 |
| baseline → optimized | remove-effects-existing | nyxus | ashroot | 1024 | -91,145 |
| baseline → optimized | remove-effects-missing | nyxus | ashroot | 32 | -152 |
| baseline → optimized | remove-many-two | nyxus | ashroot | 32 | +390 |
| baseline → optimized | remove-many-duplicates | nyxus | ashroot | 32 | +390 |
| baseline → optimized | remove-many-missing | nyxus | ashroot | 32 | -2 |
| baseline → optimized | clear-table | nyxus | ashroot | 32 | +6,391 |
| baseline → optimized | clear-table | nyxus | ashroot | 1024 | +187,433 |
| baseline → optimized | clear-table-empty | nyxus | ashroot | 32 | -1 |
| baseline → optimized | clear-table-zero-rows | nyxus | ashroot | 32 | -2 |
| baseline → optimized | clear-table-zero-edges | nyxus | ashroot | 32 | +1 |
| baseline → optimized | clear-table-zero-bytes | nyxus | ashroot | 32 | -2 |
| baseline → optimized | clear-table-bound-rows | nyxus | ashroot | 32 | -2 |
| baseline → optimized | clear-table-bound-bytes | nyxus | ashroot | 32 | -2 |
| baseline → optimized | clear-all | nyxus | ashroot | 32 | +0 |
| baseline → optimized | clear-all | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | clear-all-empty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | clear-all-zero-rows | nyxus | ashroot | 32 | +0 |
| baseline → optimized | clear-all-zero-bytes | nyxus | ashroot | 32 | +0 |
| baseline → optimized | clear-all-bound-rows | nyxus | ashroot | 32 | +0 |
| baseline → optimized | clear-all-bound-bytes | nyxus | ashroot | 32 | +0 |
| baseline → optimized | relationship-cascade | nyxus | ashroot | 32 | +462 |
| baseline → optimized | relationship-restrict | nyxus | ashroot | 32 | +0 |
| baseline → optimized | relationship-null | nyxus | ashroot | 32 | +231 |
| baseline → optimized | relationship-null-conflict | nyxus | ashroot | 32 | +0 |
| baseline → optimized | relationship-null-grouped | nyxus | ashroot | 32 | +462 |
| baseline → optimized | relationship-null-alias | nyxus | ashroot | 32 | +231 |
| baseline → optimized | relationship-cascade-bound-rows | nyxus | ashroot | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-edges | nyxus | ashroot | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-bytes | nyxus | ashroot | 32 | +0 |
| baseline → optimized | relationship-cycle-diamond | nyxus | ashroot | 32 | +691 |
| baseline → optimized | bind-full-world | nyxus | ashroot | 32 | +0 |
| baseline → optimized | create-attach-bind | nyxus | ashroot | 32 | +0 |
| baseline → optimized | planner-empty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | planner-cascade | nyxus | ashroot | 32 | +0 |
| baseline → optimized | planner-restrict | nyxus | ashroot | 32 | +0 |
| baseline → optimized | planner-null | nyxus | ashroot | 32 | +0 |
| baseline → optimized | plan-accessors-empty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | plan-accessors-cascade | nyxus | ashroot | 32 | +0 |
| baseline → optimized | plan-accessors-restrict | nyxus | ashroot | 32 | +0 |
| baseline → optimized | plan-accessors-null | nyxus | ashroot | 32 | +0 |
| baseline → optimized | text-empty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | text-valid | nyxus | ashroot | 32 | +0 |
| baseline → optimized | text-utf8-full | nyxus | ashroot | 32 | +0 |
| baseline → optimized | text-overlength | nyxus | ashroot | 32 | +0 |
| baseline → optimized | key-codec | nyxus | ashroot | 32 | +0 |
| baseline → optimized | owning-projected | nyxus | ashroot | 32 | +0 |
| baseline → optimized | owning-body | nyxus | ashroot | 32 | +0 |
| baseline → optimized | owning-contains | nyxus | ashroot | 32 | +0 |
| baseline → optimized | owning-replace | nyxus | ashroot | 32 | -903 |
| baseline → optimized | component-primary-empty | nyxus | ashroot | 32 | +43 |
| baseline → optimized | component-primary | nyxus | ashroot | 32 | +33 |
| baseline → optimized | component-primary | nyxus | ashroot | 1024 | +35 |
| baseline → optimized | component-composed-five-empty | nyxus | ashroot | 32 | +43 |
| baseline → optimized | component-composed-five | nyxus | ashroot | 32 | +33 |
| baseline → optimized | component-composed-five | nyxus | ashroot | 1024 | +35 |
| baseline → optimized | component-validation | nyxus | ashroot | 32 | +0 |
| baseline → optimized | component-projections | nyxus | ashroot | 32 | +0 |
| baseline → optimized | component-index-0-empty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | component-index-0 | nyxus | ashroot | 32 | +0 |
| baseline → optimized | component-index-0 | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | component-index-1-empty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | component-index-1 | nyxus | ashroot | 32 | +0 |
| baseline → optimized | component-index-1 | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | component-index-2-empty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | component-index-2 | nyxus | ashroot | 32 | +0 |
| baseline → optimized | component-index-2 | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | component-index-3-empty | nyxus | ashroot | 32 | +0 |
| baseline → optimized | component-index-3 | nyxus | ashroot | 32 | +0 |
| baseline → optimized | component-index-3 | nyxus | ashroot | 1024 | +0 |
| baseline → optimized | component-unique-map | nyxus | ashroot | 32 | +0 |
| baseline → optimized | component-unique-set | nyxus | ashroot | 32 | +0 |
| baseline → optimized | component-sorted-build | nyxus | ashroot | 32 | +0 |
| baseline → optimized | migration-12 | nyxus | ashroot | 32 | +2,480 |
| baseline → optimized | migration-20 | nyxus | ashroot | 32 | +67 |
| baseline → optimized | migration-20 | nyxus | ashroot | 1024 | +67 |
| baseline → optimized | migration-21 | nyxus | ashroot | 32 | +2,450 |
| baseline → optimized | migration-21 | nyxus | ashroot | 1024 | +65,340 |
| baseline → optimized | migration-22 | nyxus | ashroot | 32 | +2,399 |
| baseline → optimized | migration-22 | nyxus | ashroot | 1024 | +63,305 |
| baseline → optimized | migration-23 | nyxus | ashroot | 32 | +67 |
| baseline → optimized | migration-24 | nyxus | ashroot | 32 | +1,289 |
| baseline → optimized | migration-24 | nyxus | ashroot | 1024 | +38,701 |
| baseline → optimized | migration-26 | nyxus | ashroot | 32 | +800 |
| baseline → optimized | migration-bad-final-parent | nyxus | ashroot | 32 | +1,289 |
| baseline → optimized | migration-bad-final-parent | nyxus | ashroot | 1024 | +38,701 |
| baseline → optimized | migration-late-trap | nyxus | ashroot | 32 | +2,450 |
| baseline → optimized | migration-late-trap | nyxus | ashroot | 1024 | +65,340 |
| baseline → optimized | migration-mapper-refusal | nyxus | ashroot | 32 | +55 |
| baseline → optimized | migration-mapper-refusal | nyxus | ashroot | 1024 | +55 |
| baseline → optimized | remove-missing-tiny-byte-budget | nyxus | ashroot | 32 | -198 |
| baseline → optimized | remove-present-tiny-byte-budget | nyxus | ashroot | 32 | -308 |
| baseline → optimized | remove-effects-missing-tiny-byte-budget | nyxus | ashroot | 32 | -198 |
| baseline → optimized | remove-effects-present-tiny-byte-budget | nyxus | ashroot | 32 | -308 |
| baseline → optimized | frame-hit | hylix | ashroot | 32 | +0 |
| baseline → optimized | frame-hit | hylix | ashroot | 1024 | +0 |
| baseline → optimized | read-empty-hit | hylix | ashroot | 32 | +0 |
| baseline → optimized | read-empty-hit | hylix | ashroot | 1024 | +0 |
| baseline → optimized | db-with-row-hit | hylix | ashroot | 32 | +0 |
| baseline → optimized | db-with-row-hit | hylix | ashroot | 1024 | +0 |
| baseline → optimized | db-with-row-miss | hylix | ashroot | 32 | +0 |
| baseline → optimized | table-with-row-hit | hylix | ashroot | 32 | +0 |
| baseline → optimized | table-with-row-hit | hylix | ashroot | 1024 | +0 |
| baseline → optimized | table-with-row-miss | hylix | ashroot | 32 | +0 |
| baseline → optimized | db-contains-hit | hylix | ashroot | 32 | +0 |
| baseline → optimized | db-contains-hit | hylix | ashroot | 1024 | +0 |
| baseline → optimized | db-contains-miss | hylix | ashroot | 32 | +0 |
| baseline → optimized | table-contains-hit | hylix | ashroot | 32 | +0 |
| baseline → optimized | table-contains-hit | hylix | ashroot | 1024 | +0 |
| baseline → optimized | table-contains-miss | hylix | ashroot | 32 | +0 |
| baseline → optimized | length-nonempty | hylix | ashroot | 32 | +0 |
| baseline → optimized | length-nonempty | hylix | ashroot | 1024 | +0 |
| baseline → optimized | length-zero | hylix | ashroot | 32 | +0 |
| baseline → optimized | empty-nonempty | hylix | ashroot | 32 | +0 |
| baseline → optimized | empty-nonempty | hylix | ashroot | 1024 | +0 |
| baseline → optimized | empty-zero | hylix | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-all | hylix | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-all | hylix | ashroot | 1024 | +0 |
| baseline → optimized | scan-keys-zero | hylix | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-bounded | hylix | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-after | hylix | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-reversed | hylix | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-bad-kind | hylix | ashroot | 32 | +0 |
| baseline → optimized | rows-all | hylix | ashroot | 32 | +0 |
| baseline → optimized | rows-all | hylix | ashroot | 1024 | +0 |
| baseline → optimized | rows-prefix | hylix | ashroot | 32 | +0 |
| baseline → optimized | rows-zero | hylix | ashroot | 32 | +0 |
| baseline → optimized | rows-filter | hylix | ashroot | 32 | +0 |
| baseline → optimized | rows-mapper-first | hylix | ashroot | 32 | +0 |
| baseline → optimized | rows-mapper-third | hylix | ashroot | 32 | +0 |
| baseline → optimized | rows-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | rows-bounded | hylix | ashroot | 32 | +0 |
| baseline → optimized | visit-all | hylix | ashroot | 32 | +0 |
| baseline → optimized | visit-all | hylix | ashroot | 1024 | +0 |
| baseline → optimized | visit-prefix | hylix | ashroot | 32 | +0 |
| baseline → optimized | visit-zero | hylix | ashroot | 32 | +0 |
| baseline → optimized | visit-filter | hylix | ashroot | 32 | +0 |
| baseline → optimized | visit-mapper-first | hylix | ashroot | 32 | +0 |
| baseline → optimized | visit-mapper-third | hylix | ashroot | 32 | +0 |
| baseline → optimized | visit-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | visit-bounded | hylix | ashroot | 32 | +0 |
| baseline → optimized | lookup-ordered | hylix | ashroot | 32 | +0 |
| baseline → optimized | lookup-prefix | hylix | ashroot | 32 | +0 |
| baseline → optimized | lookup-take | hylix | ashroot | 32 | +0 |
| baseline → optimized | lookup-zero | hylix | ashroot | 32 | +0 |
| baseline → optimized | lookup-filter | hylix | ashroot | 32 | +0 |
| baseline → optimized | lookup-error | hylix | ashroot | 32 | +0 |
| baseline → optimized | rows-hint-initial | hylix | ashroot | 32 | +0 |
| baseline → optimized | rows-hint-partial | hylix | ashroot | 32 | +0 |
| baseline → optimized | rows-hint-filter | hylix | ashroot | 32 | +0 |
| baseline → optimized | rows-hint-exhausted | hylix | ashroot | 32 | +0 |
| baseline → optimized | lookup-hint-initial | hylix | ashroot | 32 | +0 |
| baseline → optimized | lookup-hint-partial | hylix | ashroot | 32 | +0 |
| baseline → optimized | lookup-hint-filter | hylix | ashroot | 32 | +0 |
| baseline → optimized | lookup-hint-exhausted | hylix | ashroot | 32 | +0 |
| baseline → optimized | entries-hint-initial | hylix | ashroot | 32 | +0 |
| baseline → optimized | entries-hint-partial | hylix | ashroot | 32 | +0 |
| baseline → optimized | entries-hint-filter | hylix | ashroot | 32 | +0 |
| baseline → optimized | entries-hint-exhausted | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-view | hylix | ashroot | 32 | +0 |
| baseline → optimized | query-view | hylix | ashroot | 32 | +0 |
| baseline → optimized | custom-query | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-length | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-length | hylix | ashroot | 1024 | +0 |
| baseline → optimized | index-length-zero | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-empty | hylix | ashroot | 1024 | +0 |
| baseline → optimized | index-empty-zero | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-first-hit | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-first-miss | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-first-name | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-scan-score | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-scan-score | hylix | ashroot | 1024 | +0 |
| baseline → optimized | index-scan-zero | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-scan-country-after | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-scan-text | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-scan-bounds | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-scan-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | entries-score | hylix | ashroot | 32 | +0 |
| baseline → optimized | entries-score | hylix | ashroot | 1024 | +0 |
| baseline → optimized | entries-zero | hylix | ashroot | 32 | +0 |
| baseline → optimized | entries-country-after | hylix | ashroot | 32 | +0 |
| baseline → optimized | entries-text | hylix | ashroot | 32 | +0 |
| baseline → optimized | entries-bounds | hylix | ashroot | 32 | +0 |
| baseline → optimized | entries-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-rows-score | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-rows-score | hylix | ashroot | 1024 | +0 |
| baseline → optimized | index-rows-zero | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-rows-country-after | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-rows-text | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-rows-bounds | hylix | ashroot | 32 | +0 |
| baseline → optimized | index-rows-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | descending-tie-order | hylix | ashroot | 32 | +0 |
| baseline → optimized | composite-range | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-table-0 | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-table-0 | hylix | ashroot | 1024 | +0 |
| baseline → optimized | insert-table-1 | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-table-2 | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-table-2 | hylix | ashroot | 1024 | +0 |
| baseline → optimized | insert-table-3 | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-table-4 | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-table-10 | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-table-11 | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-four-minimum | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-duplicate | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-invalid-age | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-long-name | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-unique | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-sparse-absent | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-missing-parent | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-bad-canonical-null | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-self-reference | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-same | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-score-only | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-score-only | hylix | ashroot | 1024 | +0 |
| baseline → optimized | replace-all-indexes | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-missing | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-invalid | hylix | ashroot | 32 | +0 |
| baseline → optimized | upsert-same | hylix | ashroot | 32 | +0 |
| baseline → optimized | upsert-score-only | hylix | ashroot | 32 | +0 |
| baseline → optimized | upsert-score-only | hylix | ashroot | 1024 | +0 |
| baseline → optimized | upsert-all-indexes | hylix | ashroot | 32 | +0 |
| baseline → optimized | upsert-missing | hylix | ashroot | 32 | +0 |
| baseline → optimized | upsert-invalid | hylix | ashroot | 32 | +0 |
| baseline → optimized | update-same | hylix | ashroot | 32 | +0 |
| baseline → optimized | update-score-only | hylix | ashroot | 32 | +0 |
| baseline → optimized | update-score-only | hylix | ashroot | 1024 | +0 |
| baseline → optimized | update-all-indexes | hylix | ashroot | 32 | +0 |
| baseline → optimized | update-missing | hylix | ashroot | 32 | +0 |
| baseline → optimized | update-invalid | hylix | ashroot | 32 | +0 |
| baseline → optimized | update-factory-refusal | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-unique-refusal | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-sparse-absence | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-sparse-presence | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-batch-0 | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-batch-1 | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-batch-16 | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-batch-100 | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-batch-failure-0 | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-batch-failure-7 | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-batch-failure-15 | hylix | ashroot | 32 | +0 |
| baseline → optimized | insert-batch-suffix | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-batch-0 | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-batch-1 | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-batch-16 | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-batch-100 | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-batch-failure-0 | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-batch-failure-7 | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-batch-failure-15 | hylix | ashroot | 32 | +0 |
| baseline → optimized | replace-batch-suffix | hylix | ashroot | 32 | +0 |
| baseline → optimized | upsert-batch-0 | hylix | ashroot | 32 | +0 |
| baseline → optimized | upsert-batch-1 | hylix | ashroot | 32 | +0 |
| baseline → optimized | upsert-batch-16 | hylix | ashroot | 32 | +0 |
| baseline → optimized | upsert-batch-100 | hylix | ashroot | 32 | +0 |
| baseline → optimized | upsert-batch-failure-0 | hylix | ashroot | 32 | +0 |
| baseline → optimized | upsert-batch-failure-7 | hylix | ashroot | 32 | +0 |
| baseline → optimized | upsert-batch-failure-15 | hylix | ashroot | 32 | +0 |
| baseline → optimized | upsert-batch-suffix | hylix | ashroot | 32 | +0 |
| baseline → optimized | atomic-success | hylix | ashroot | 32 | +0 |
| baseline → optimized | atomic-late-refusal | hylix | ashroot | 32 | +0 |
| baseline → optimized | atomic-explicit-trap | hylix | ashroot | 32 | +0 |
| baseline → optimized | atomic-factory-trap | hylix | ashroot | 32 | +0 |
| baseline → optimized | remove-existing | hylix | ashroot | 32 | -10,967 |
| baseline → optimized | remove-existing | hylix | ashroot | 1024 | -11,946 |
| baseline → optimized | remove-missing | hylix | ashroot | 32 | -112 |
| baseline → optimized | remove-effects-existing | hylix | ashroot | 32 | -10,967 |
| baseline → optimized | remove-effects-existing | hylix | ashroot | 1024 | -11,946 |
| baseline → optimized | remove-effects-missing | hylix | ashroot | 32 | -112 |
| baseline → optimized | remove-many-two | hylix | ashroot | 32 | -4 |
| baseline → optimized | remove-many-duplicates | hylix | ashroot | 32 | -4 |
| baseline → optimized | remove-many-missing | hylix | ashroot | 32 | +0 |
| baseline → optimized | clear-table | hylix | ashroot | 32 | -64 |
| baseline → optimized | clear-table | hylix | ashroot | 1024 | -2,048 |
| baseline → optimized | clear-table-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | clear-table-zero-rows | hylix | ashroot | 32 | +0 |
| baseline → optimized | clear-table-zero-edges | hylix | ashroot | 32 | +0 |
| baseline → optimized | clear-table-zero-bytes | hylix | ashroot | 32 | +0 |
| baseline → optimized | clear-table-bound-rows | hylix | ashroot | 32 | +0 |
| baseline → optimized | clear-table-bound-bytes | hylix | ashroot | 32 | +0 |
| baseline → optimized | clear-all | hylix | ashroot | 32 | +0 |
| baseline → optimized | clear-all | hylix | ashroot | 1024 | +0 |
| baseline → optimized | clear-all-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | clear-all-zero-rows | hylix | ashroot | 32 | +0 |
| baseline → optimized | clear-all-zero-bytes | hylix | ashroot | 32 | +0 |
| baseline → optimized | clear-all-bound-rows | hylix | ashroot | 32 | +0 |
| baseline → optimized | clear-all-bound-bytes | hylix | ashroot | 32 | +0 |
| baseline → optimized | relationship-cascade | hylix | ashroot | 32 | +0 |
| baseline → optimized | relationship-restrict | hylix | ashroot | 32 | +0 |
| baseline → optimized | relationship-null | hylix | ashroot | 32 | +0 |
| baseline → optimized | relationship-null-conflict | hylix | ashroot | 32 | +0 |
| baseline → optimized | relationship-null-grouped | hylix | ashroot | 32 | +0 |
| baseline → optimized | relationship-null-alias | hylix | ashroot | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-rows | hylix | ashroot | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-edges | hylix | ashroot | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-bytes | hylix | ashroot | 32 | +0 |
| baseline → optimized | relationship-cycle-diamond | hylix | ashroot | 32 | +0 |
| baseline → optimized | bind-full-world | hylix | ashroot | 32 | +0 |
| baseline → optimized | create-attach-bind | hylix | ashroot | 32 | +0 |
| baseline → optimized | planner-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | planner-cascade | hylix | ashroot | 32 | +0 |
| baseline → optimized | planner-restrict | hylix | ashroot | 32 | +0 |
| baseline → optimized | planner-null | hylix | ashroot | 32 | +0 |
| baseline → optimized | plan-accessors-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | plan-accessors-cascade | hylix | ashroot | 32 | +0 |
| baseline → optimized | plan-accessors-restrict | hylix | ashroot | 32 | +0 |
| baseline → optimized | plan-accessors-null | hylix | ashroot | 32 | +0 |
| baseline → optimized | text-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | text-valid | hylix | ashroot | 32 | +0 |
| baseline → optimized | text-utf8-full | hylix | ashroot | 32 | +0 |
| baseline → optimized | text-overlength | hylix | ashroot | 32 | +0 |
| baseline → optimized | key-codec | hylix | ashroot | 32 | +0 |
| baseline → optimized | owning-projected | hylix | ashroot | 32 | +0 |
| baseline → optimized | owning-body | hylix | ashroot | 32 | +0 |
| baseline → optimized | owning-contains | hylix | ashroot | 32 | +0 |
| baseline → optimized | owning-replace | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-primary-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-primary | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-primary | hylix | ashroot | 1024 | +0 |
| baseline → optimized | component-composed-five-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-composed-five | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-composed-five | hylix | ashroot | 1024 | +0 |
| baseline → optimized | component-validation | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-projections | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-index-0-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-index-0 | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-index-0 | hylix | ashroot | 1024 | +0 |
| baseline → optimized | component-index-1-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-index-1 | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-index-1 | hylix | ashroot | 1024 | +0 |
| baseline → optimized | component-index-2-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-index-2 | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-index-2 | hylix | ashroot | 1024 | +0 |
| baseline → optimized | component-index-3-empty | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-index-3 | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-index-3 | hylix | ashroot | 1024 | +0 |
| baseline → optimized | component-unique-map | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-unique-set | hylix | ashroot | 32 | +0 |
| baseline → optimized | component-sorted-build | hylix | ashroot | 32 | +0 |
| baseline → optimized | migration-12 | hylix | ashroot | 32 | +128 |
| baseline → optimized | migration-20 | hylix | ashroot | 32 | +128 |
| baseline → optimized | migration-20 | hylix | ashroot | 1024 | +128 |
| baseline → optimized | migration-21 | hylix | ashroot | 32 | +128 |
| baseline → optimized | migration-21 | hylix | ashroot | 1024 | +128 |
| baseline → optimized | migration-22 | hylix | ashroot | 32 | +128 |
| baseline → optimized | migration-22 | hylix | ashroot | 1024 | +128 |
| baseline → optimized | migration-23 | hylix | ashroot | 32 | +128 |
| baseline → optimized | migration-24 | hylix | ashroot | 32 | +128 |
| baseline → optimized | migration-24 | hylix | ashroot | 1024 | +128 |
| baseline → optimized | migration-26 | hylix | ashroot | 32 | +128 |
| baseline → optimized | migration-bad-final-parent | hylix | ashroot | 32 | +128 |
| baseline → optimized | migration-bad-final-parent | hylix | ashroot | 1024 | +128 |
| baseline → optimized | migration-late-trap | hylix | ashroot | 32 | +128 |
| baseline → optimized | migration-late-trap | hylix | ashroot | 1024 | +128 |
| baseline → optimized | migration-mapper-refusal | hylix | ashroot | 32 | +128 |
| baseline → optimized | migration-mapper-refusal | hylix | ashroot | 1024 | +128 |
| baseline → optimized | remove-missing-tiny-byte-budget | hylix | ashroot | 32 | -175 |
| baseline → optimized | remove-present-tiny-byte-budget | hylix | ashroot | 32 | -285 |
| baseline → optimized | remove-effects-missing-tiny-byte-budget | hylix | ashroot | 32 | -175 |
| baseline → optimized | remove-effects-present-tiny-byte-budget | hylix | ashroot | 32 | -285 |
| baseline → optimized | frame-hit | minima | ashroot | 32 | +0 |
| baseline → optimized | frame-hit | minima | ashroot | 1024 | +0 |
| baseline → optimized | read-empty-hit | minima | ashroot | 32 | +0 |
| baseline → optimized | read-empty-hit | minima | ashroot | 1024 | +0 |
| baseline → optimized | db-with-row-hit | minima | ashroot | 32 | +0 |
| baseline → optimized | db-with-row-hit | minima | ashroot | 1024 | +0 |
| baseline → optimized | db-with-row-miss | minima | ashroot | 32 | +0 |
| baseline → optimized | table-with-row-hit | minima | ashroot | 32 | +0 |
| baseline → optimized | table-with-row-hit | minima | ashroot | 1024 | +0 |
| baseline → optimized | table-with-row-miss | minima | ashroot | 32 | +0 |
| baseline → optimized | db-contains-hit | minima | ashroot | 32 | +107 |
| baseline → optimized | db-contains-hit | minima | ashroot | 1024 | +107 |
| baseline → optimized | db-contains-miss | minima | ashroot | 32 | +0 |
| baseline → optimized | table-contains-hit | minima | ashroot | 32 | +107 |
| baseline → optimized | table-contains-hit | minima | ashroot | 1024 | +107 |
| baseline → optimized | table-contains-miss | minima | ashroot | 32 | +0 |
| baseline → optimized | length-nonempty | minima | ashroot | 32 | +0 |
| baseline → optimized | length-nonempty | minima | ashroot | 1024 | +0 |
| baseline → optimized | length-zero | minima | ashroot | 32 | +0 |
| baseline → optimized | empty-nonempty | minima | ashroot | 32 | +0 |
| baseline → optimized | empty-nonempty | minima | ashroot | 1024 | +0 |
| baseline → optimized | empty-zero | minima | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-all | minima | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-all | minima | ashroot | 1024 | +0 |
| baseline → optimized | scan-keys-zero | minima | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-bounded | minima | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-after | minima | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-reversed | minima | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | scan-keys-bad-kind | minima | ashroot | 32 | +0 |
| baseline → optimized | rows-all | minima | ashroot | 32 | +0 |
| baseline → optimized | rows-all | minima | ashroot | 1024 | +0 |
| baseline → optimized | rows-prefix | minima | ashroot | 32 | +0 |
| baseline → optimized | rows-zero | minima | ashroot | 32 | +0 |
| baseline → optimized | rows-filter | minima | ashroot | 32 | +0 |
| baseline → optimized | rows-mapper-first | minima | ashroot | 32 | +0 |
| baseline → optimized | rows-mapper-third | minima | ashroot | 32 | +0 |
| baseline → optimized | rows-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | rows-bounded | minima | ashroot | 32 | +0 |
| baseline → optimized | visit-all | minima | ashroot | 32 | +0 |
| baseline → optimized | visit-all | minima | ashroot | 1024 | +0 |
| baseline → optimized | visit-prefix | minima | ashroot | 32 | +0 |
| baseline → optimized | visit-zero | minima | ashroot | 32 | +0 |
| baseline → optimized | visit-filter | minima | ashroot | 32 | +0 |
| baseline → optimized | visit-mapper-first | minima | ashroot | 32 | +0 |
| baseline → optimized | visit-mapper-third | minima | ashroot | 32 | +0 |
| baseline → optimized | visit-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | visit-bounded | minima | ashroot | 32 | +0 |
| baseline → optimized | lookup-ordered | minima | ashroot | 32 | +0 |
| baseline → optimized | lookup-prefix | minima | ashroot | 32 | +0 |
| baseline → optimized | lookup-take | minima | ashroot | 32 | +0 |
| baseline → optimized | lookup-zero | minima | ashroot | 32 | +0 |
| baseline → optimized | lookup-filter | minima | ashroot | 32 | +0 |
| baseline → optimized | lookup-error | minima | ashroot | 32 | +0 |
| baseline → optimized | rows-hint-initial | minima | ashroot | 32 | +0 |
| baseline → optimized | rows-hint-partial | minima | ashroot | 32 | +0 |
| baseline → optimized | rows-hint-filter | minima | ashroot | 32 | +0 |
| baseline → optimized | rows-hint-exhausted | minima | ashroot | 32 | +0 |
| baseline → optimized | lookup-hint-initial | minima | ashroot | 32 | +0 |
| baseline → optimized | lookup-hint-partial | minima | ashroot | 32 | +0 |
| baseline → optimized | lookup-hint-filter | minima | ashroot | 32 | +0 |
| baseline → optimized | lookup-hint-exhausted | minima | ashroot | 32 | +0 |
| baseline → optimized | entries-hint-initial | minima | ashroot | 32 | +0 |
| baseline → optimized | entries-hint-partial | minima | ashroot | 32 | +0 |
| baseline → optimized | entries-hint-filter | minima | ashroot | 32 | +0 |
| baseline → optimized | entries-hint-exhausted | minima | ashroot | 32 | +0 |
| baseline → optimized | index-view | minima | ashroot | 32 | +0 |
| baseline → optimized | query-view | minima | ashroot | 32 | +0 |
| baseline → optimized | custom-query | minima | ashroot | 32 | +0 |
| baseline → optimized | index-length | minima | ashroot | 32 | +0 |
| baseline → optimized | index-length | minima | ashroot | 1024 | +0 |
| baseline → optimized | index-length-zero | minima | ashroot | 32 | +0 |
| baseline → optimized | index-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | index-empty | minima | ashroot | 1024 | +0 |
| baseline → optimized | index-empty-zero | minima | ashroot | 32 | +0 |
| baseline → optimized | index-first-hit | minima | ashroot | 32 | +0 |
| baseline → optimized | index-first-miss | minima | ashroot | 32 | +0 |
| baseline → optimized | index-first-name | minima | ashroot | 32 | +0 |
| baseline → optimized | index-scan-score | minima | ashroot | 32 | +0 |
| baseline → optimized | index-scan-score | minima | ashroot | 1024 | +0 |
| baseline → optimized | index-scan-zero | minima | ashroot | 32 | +0 |
| baseline → optimized | index-scan-country-after | minima | ashroot | 32 | +0 |
| baseline → optimized | index-scan-text | minima | ashroot | 32 | +0 |
| baseline → optimized | index-scan-bounds | minima | ashroot | 32 | +0 |
| baseline → optimized | index-scan-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | entries-score | minima | ashroot | 32 | +0 |
| baseline → optimized | entries-score | minima | ashroot | 1024 | +0 |
| baseline → optimized | entries-zero | minima | ashroot | 32 | +0 |
| baseline → optimized | entries-country-after | minima | ashroot | 32 | +0 |
| baseline → optimized | entries-text | minima | ashroot | 32 | +0 |
| baseline → optimized | entries-bounds | minima | ashroot | 32 | +0 |
| baseline → optimized | entries-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | index-rows-score | minima | ashroot | 32 | +0 |
| baseline → optimized | index-rows-score | minima | ashroot | 1024 | +0 |
| baseline → optimized | index-rows-zero | minima | ashroot | 32 | +0 |
| baseline → optimized | index-rows-country-after | minima | ashroot | 32 | +0 |
| baseline → optimized | index-rows-text | minima | ashroot | 32 | +0 |
| baseline → optimized | index-rows-bounds | minima | ashroot | 32 | +0 |
| baseline → optimized | index-rows-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | descending-tie-order | minima | ashroot | 32 | +0 |
| baseline → optimized | composite-range | minima | ashroot | 32 | +0 |
| baseline → optimized | insert-table-0 | minima | ashroot | 32 | -1,461 |
| baseline → optimized | insert-table-0 | minima | ashroot | 1024 | -2,213 |
| baseline → optimized | insert-table-1 | minima | ashroot | 32 | -1,456 |
| baseline → optimized | insert-table-2 | minima | ashroot | 32 | -1,490 |
| baseline → optimized | insert-table-2 | minima | ashroot | 1024 | -2,242 |
| baseline → optimized | insert-table-3 | minima | ashroot | 32 | -1,819 |
| baseline → optimized | insert-table-4 | minima | ashroot | 32 | -1,448 |
| baseline → optimized | insert-table-10 | minima | ashroot | 32 | -1,448 |
| baseline → optimized | insert-table-11 | minima | ashroot | 32 | -1,467 |
| baseline → optimized | insert-four-minimum | minima | ashroot | 32 | -1,490 |
| baseline → optimized | insert-duplicate | minima | ashroot | 32 | -771 |
| baseline → optimized | insert-invalid-age | minima | ashroot | 32 | +17 |
| baseline → optimized | insert-long-name | minima | ashroot | 32 | +0 |
| baseline → optimized | insert-unique | minima | ashroot | 32 | -16 |
| baseline → optimized | insert-sparse-absent | minima | ashroot | 32 | -1,448 |
| baseline → optimized | insert-missing-parent | minima | ashroot | 32 | -1 |
| baseline → optimized | insert-bad-canonical-null | minima | ashroot | 32 | -11 |
| baseline → optimized | insert-self-reference | minima | ashroot | 32 | +0 |
| baseline → optimized | replace-same | minima | ashroot | 32 | -449 |
| baseline → optimized | replace-score-only | minima | ashroot | 32 | -449 |
| baseline → optimized | replace-score-only | minima | ashroot | 1024 | -565 |
| baseline → optimized | replace-all-indexes | minima | ashroot | 32 | -449 |
| baseline → optimized | replace-missing | minima | ashroot | 32 | -29 |
| baseline → optimized | replace-invalid | minima | ashroot | 32 | -35 |
| baseline → optimized | upsert-same | minima | ashroot | 32 | -454 |
| baseline → optimized | upsert-score-only | minima | ashroot | 32 | -454 |
| baseline → optimized | upsert-score-only | minima | ashroot | 1024 | -570 |
| baseline → optimized | upsert-all-indexes | minima | ashroot | 32 | -454 |
| baseline → optimized | upsert-missing | minima | ashroot | 32 | -1,502 |
| baseline → optimized | upsert-invalid | minima | ashroot | 32 | -44 |
| baseline → optimized | update-same | minima | ashroot | 32 | -499 |
| baseline → optimized | update-score-only | minima | ashroot | 32 | -499 |
| baseline → optimized | update-score-only | minima | ashroot | 1024 | -615 |
| baseline → optimized | update-all-indexes | minima | ashroot | 32 | -499 |
| baseline → optimized | update-missing | minima | ashroot | 32 | -27 |
| baseline → optimized | update-invalid | minima | ashroot | 32 | -46 |
| baseline → optimized | update-factory-refusal | minima | ashroot | 32 | -44 |
| baseline → optimized | replace-unique-refusal | minima | ashroot | 32 | -46 |
| baseline → optimized | replace-sparse-absence | minima | ashroot | 32 | -398 |
| baseline → optimized | replace-sparse-presence | minima | ashroot | 32 | -455 |
| baseline → optimized | insert-batch-0 | minima | ashroot | 32 | +0 |
| baseline → optimized | insert-batch-1 | minima | ashroot | 32 | -1,490 |
| baseline → optimized | insert-batch-16 | minima | ashroot | 32 | -22,064 |
| baseline → optimized | insert-batch-100 | minima | ashroot | 32 | -166,648 |
| baseline → optimized | insert-batch-failure-0 | minima | ashroot | 32 | -822 |
| baseline → optimized | insert-batch-failure-7 | minima | ashroot | 32 | -10,116 |
| baseline → optimized | insert-batch-failure-15 | minima | ashroot | 32 | -21,592 |
| baseline → optimized | insert-batch-suffix | minima | ashroot | 32 | -9,320 |
| baseline → optimized | replace-batch-0 | minima | ashroot | 32 | +0 |
| baseline → optimized | replace-batch-1 | minima | ashroot | 32 | -428 |
| baseline → optimized | replace-batch-16 | minima | ashroot | 32 | -8,466 |
| baseline → optimized | replace-batch-100 | minima | ashroot | 32 | -60,188 |
| baseline → optimized | replace-batch-failure-0 | minima | ashroot | 32 | +9 |
| baseline → optimized | replace-batch-failure-7 | minima | ashroot | 32 | -3,579 |
| baseline → optimized | replace-batch-failure-15 | minima | ashroot | 32 | -7,929 |
| baseline → optimized | replace-batch-suffix | minima | ashroot | 32 | -3,565 |
| baseline → optimized | upsert-batch-0 | minima | ashroot | 32 | +0 |
| baseline → optimized | upsert-batch-1 | minima | ashroot | 32 | -1,490 |
| baseline → optimized | upsert-batch-16 | minima | ashroot | 32 | -22,064 |
| baseline → optimized | upsert-batch-100 | minima | ashroot | 32 | -166,648 |
| baseline → optimized | upsert-batch-failure-0 | minima | ashroot | 32 | -32 |
| baseline → optimized | upsert-batch-failure-7 | minima | ashroot | 32 | -3,609 |
| baseline → optimized | upsert-batch-failure-15 | minima | ashroot | 32 | -7,959 |
| baseline → optimized | upsert-batch-suffix | minima | ashroot | 32 | -9,320 |
| baseline → optimized | atomic-success | minima | ashroot | 32 | -2,610 |
| baseline → optimized | atomic-late-refusal | minima | ashroot | 32 | -2,261 |
| baseline → optimized | atomic-explicit-trap | minima | ashroot | 32 | -2,610 |
| baseline → optimized | atomic-factory-trap | minima | ashroot | 32 | -1,490 |
| baseline → optimized | remove-existing | minima | ashroot | 32 | -9,782 |
| baseline → optimized | remove-existing | minima | ashroot | 1024 | -10,142 |
| baseline → optimized | remove-missing | minima | ashroot | 32 | -191 |
| baseline → optimized | remove-effects-existing | minima | ashroot | 32 | -9,782 |
| baseline → optimized | remove-effects-existing | minima | ashroot | 1024 | -10,142 |
| baseline → optimized | remove-effects-missing | minima | ashroot | 32 | -191 |
| baseline → optimized | remove-many-two | minima | ashroot | 32 | +1,634 |
| baseline → optimized | remove-many-duplicates | minima | ashroot | 32 | +1,634 |
| baseline → optimized | remove-many-missing | minima | ashroot | 32 | +107 |
| baseline → optimized | clear-table | minima | ashroot | 32 | +26,264 |
| baseline → optimized | clear-table | minima | ashroot | 1024 | +823,338 |
| baseline → optimized | clear-table-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | clear-table-zero-rows | minima | ashroot | 32 | +0 |
| baseline → optimized | clear-table-zero-edges | minima | ashroot | 32 | +0 |
| baseline → optimized | clear-table-zero-bytes | minima | ashroot | 32 | +0 |
| baseline → optimized | clear-table-bound-rows | minima | ashroot | 32 | +0 |
| baseline → optimized | clear-table-bound-bytes | minima | ashroot | 32 | +0 |
| baseline → optimized | clear-all | minima | ashroot | 32 | +0 |
| baseline → optimized | clear-all | minima | ashroot | 1024 | +0 |
| baseline → optimized | clear-all-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | clear-all-zero-rows | minima | ashroot | 32 | +0 |
| baseline → optimized | clear-all-zero-bytes | minima | ashroot | 32 | +0 |
| baseline → optimized | clear-all-bound-rows | minima | ashroot | 32 | +0 |
| baseline → optimized | clear-all-bound-bytes | minima | ashroot | 32 | +0 |
| baseline → optimized | relationship-cascade | minima | ashroot | 32 | +1,654 |
| baseline → optimized | relationship-restrict | minima | ashroot | 32 | +214 |
| baseline → optimized | relationship-null | minima | ashroot | 32 | +934 |
| baseline → optimized | relationship-null-conflict | minima | ashroot | 32 | +214 |
| baseline → optimized | relationship-null-grouped | minima | ashroot | 32 | +1,761 |
| baseline → optimized | relationship-null-alias | minima | ashroot | 32 | +934 |
| baseline → optimized | relationship-cascade-bound-rows | minima | ashroot | 32 | +214 |
| baseline → optimized | relationship-cascade-bound-edges | minima | ashroot | 32 | +214 |
| baseline → optimized | relationship-cascade-bound-bytes | minima | ashroot | 32 | +107 |
| baseline → optimized | relationship-cycle-diamond | minima | ashroot | 32 | +2,479 |
| baseline → optimized | bind-full-world | minima | ashroot | 32 | +0 |
| baseline → optimized | create-attach-bind | minima | ashroot | 32 | +0 |
| baseline → optimized | minima-root | minima | ashroot | 32 | +0 |
| baseline → optimized | minima-resource-construction | minima | ashroot | 32 | +0 |
| baseline → optimized | planner-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | planner-cascade | minima | ashroot | 32 | +0 |
| baseline → optimized | planner-restrict | minima | ashroot | 32 | +0 |
| baseline → optimized | planner-null | minima | ashroot | 32 | +0 |
| baseline → optimized | plan-accessors-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | plan-accessors-cascade | minima | ashroot | 32 | +0 |
| baseline → optimized | plan-accessors-restrict | minima | ashroot | 32 | +0 |
| baseline → optimized | plan-accessors-null | minima | ashroot | 32 | +0 |
| baseline → optimized | text-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | text-valid | minima | ashroot | 32 | +0 |
| baseline → optimized | text-utf8-full | minima | ashroot | 32 | +0 |
| baseline → optimized | text-overlength | minima | ashroot | 32 | +0 |
| baseline → optimized | key-codec | minima | ashroot | 32 | +0 |
| baseline → optimized | component-primary-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | component-primary | minima | ashroot | 32 | +0 |
| baseline → optimized | component-primary | minima | ashroot | 1024 | +0 |
| baseline → optimized | component-composed-five-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | component-composed-five | minima | ashroot | 32 | +0 |
| baseline → optimized | component-composed-five | minima | ashroot | 1024 | +0 |
| baseline → optimized | component-validation | minima | ashroot | 32 | +0 |
| baseline → optimized | component-projections | minima | ashroot | 32 | +0 |
| baseline → optimized | component-index-0-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | component-index-0 | minima | ashroot | 32 | +0 |
| baseline → optimized | component-index-0 | minima | ashroot | 1024 | +0 |
| baseline → optimized | component-index-1-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | component-index-1 | minima | ashroot | 32 | +0 |
| baseline → optimized | component-index-1 | minima | ashroot | 1024 | +0 |
| baseline → optimized | component-index-2-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | component-index-2 | minima | ashroot | 32 | +0 |
| baseline → optimized | component-index-2 | minima | ashroot | 1024 | +0 |
| baseline → optimized | component-index-3-empty | minima | ashroot | 32 | +0 |
| baseline → optimized | component-index-3 | minima | ashroot | 32 | +0 |
| baseline → optimized | component-index-3 | minima | ashroot | 1024 | +0 |
| baseline → optimized | component-unique-map | minima | ashroot | 32 | +0 |
| baseline → optimized | component-unique-set | minima | ashroot | 32 | +0 |
| baseline → optimized | component-sorted-build | minima | ashroot | 32 | +0 |
| baseline → optimized | component-grouped-read | minima | ashroot | 32 | +0 |
| baseline → optimized | migration-20 | minima | ashroot | 32 | +472 |
| baseline → optimized | migration-20 | minima | ashroot | 1024 | +472 |
| baseline → optimized | migration-21 | minima | ashroot | 32 | +2,520 |
| baseline → optimized | migration-21 | minima | ashroot | 1024 | +66,008 |
| baseline → optimized | migration-22 | minima | ashroot | 32 | +2,520 |
| baseline → optimized | migration-22 | minima | ashroot | 1024 | +66,008 |
| baseline → optimized | migration-23 | minima | ashroot | 32 | +472 |
| baseline → optimized | migration-24 | minima | ashroot | 32 | +3,896 |
| baseline → optimized | migration-24 | minima | ashroot | 1024 | +110,040 |
| baseline → optimized | migration-26 | minima | ashroot | 32 | +472 |
| baseline → optimized | migration-bad-final-parent | minima | ashroot | 32 | +472 |
| baseline → optimized | migration-bad-final-parent | minima | ashroot | 1024 | +472 |
| baseline → optimized | migration-late-trap | minima | ashroot | 32 | +2,520 |
| baseline → optimized | migration-late-trap | minima | ashroot | 1024 | +66,008 |
| baseline → optimized | migration-mapper-refusal | minima | ashroot | 32 | +472 |
| baseline → optimized | migration-mapper-refusal | minima | ashroot | 1024 | +472 |
| baseline → optimized | remove-missing-tiny-byte-budget | minima | ashroot | 32 | -178 |
| baseline → optimized | remove-present-tiny-byte-budget | minima | ashroot | 32 | -181 |
| baseline → optimized | remove-effects-missing-tiny-byte-budget | minima | ashroot | 32 | -178 |
| baseline → optimized | remove-effects-present-tiny-byte-budget | minima | ashroot | 32 | -181 |
| baseline → optimized | frame-hit | nyxus | reference | 32 | +0 |
| baseline → optimized | frame-hit | nyxus | reference | 1024 | +0 |
| baseline → optimized | read-empty-hit | nyxus | reference | 32 | +0 |
| baseline → optimized | read-empty-hit | nyxus | reference | 1024 | +0 |
| baseline → optimized | db-with-row-hit | nyxus | reference | 32 | +0 |
| baseline → optimized | db-with-row-hit | nyxus | reference | 1024 | +0 |
| baseline → optimized | db-with-row-miss | nyxus | reference | 32 | +0 |
| baseline → optimized | table-with-row-hit | nyxus | reference | 32 | +0 |
| baseline → optimized | table-with-row-hit | nyxus | reference | 1024 | +0 |
| baseline → optimized | table-with-row-miss | nyxus | reference | 32 | +0 |
| baseline → optimized | db-contains-hit | nyxus | reference | 32 | +0 |
| baseline → optimized | db-contains-hit | nyxus | reference | 1024 | +0 |
| baseline → optimized | db-contains-miss | nyxus | reference | 32 | +0 |
| baseline → optimized | table-contains-hit | nyxus | reference | 32 | +0 |
| baseline → optimized | table-contains-hit | nyxus | reference | 1024 | +0 |
| baseline → optimized | table-contains-miss | nyxus | reference | 32 | +0 |
| baseline → optimized | length-nonempty | nyxus | reference | 32 | +0 |
| baseline → optimized | length-nonempty | nyxus | reference | 1024 | +0 |
| baseline → optimized | length-zero | nyxus | reference | 32 | +0 |
| baseline → optimized | empty-nonempty | nyxus | reference | 32 | +0 |
| baseline → optimized | empty-nonempty | nyxus | reference | 1024 | +0 |
| baseline → optimized | empty-zero | nyxus | reference | 32 | +0 |
| baseline → optimized | scan-keys-all | nyxus | reference | 32 | +0 |
| baseline → optimized | scan-keys-all | nyxus | reference | 1024 | +0 |
| baseline → optimized | scan-keys-zero | nyxus | reference | 32 | +0 |
| baseline → optimized | scan-keys-bounded | nyxus | reference | 32 | +0 |
| baseline → optimized | scan-keys-after | nyxus | reference | 32 | +0 |
| baseline → optimized | scan-keys-reversed | nyxus | reference | 32 | +0 |
| baseline → optimized | scan-keys-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | scan-keys-bad-kind | nyxus | reference | 32 | +0 |
| baseline → optimized | rows-all | nyxus | reference | 32 | +0 |
| baseline → optimized | rows-all | nyxus | reference | 1024 | +0 |
| baseline → optimized | rows-prefix | nyxus | reference | 32 | +0 |
| baseline → optimized | rows-zero | nyxus | reference | 32 | +0 |
| baseline → optimized | rows-filter | nyxus | reference | 32 | +0 |
| baseline → optimized | rows-mapper-first | nyxus | reference | 32 | +0 |
| baseline → optimized | rows-mapper-third | nyxus | reference | 32 | +0 |
| baseline → optimized | rows-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | rows-bounded | nyxus | reference | 32 | +0 |
| baseline → optimized | visit-all | nyxus | reference | 32 | +0 |
| baseline → optimized | visit-all | nyxus | reference | 1024 | +0 |
| baseline → optimized | visit-prefix | nyxus | reference | 32 | +0 |
| baseline → optimized | visit-zero | nyxus | reference | 32 | +0 |
| baseline → optimized | visit-filter | nyxus | reference | 32 | +0 |
| baseline → optimized | visit-mapper-first | nyxus | reference | 32 | +0 |
| baseline → optimized | visit-mapper-third | nyxus | reference | 32 | +0 |
| baseline → optimized | visit-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | visit-bounded | nyxus | reference | 32 | +0 |
| baseline → optimized | lookup-ordered | nyxus | reference | 32 | +0 |
| baseline → optimized | lookup-prefix | nyxus | reference | 32 | +0 |
| baseline → optimized | lookup-take | nyxus | reference | 32 | +0 |
| baseline → optimized | lookup-zero | nyxus | reference | 32 | +0 |
| baseline → optimized | lookup-filter | nyxus | reference | 32 | +0 |
| baseline → optimized | lookup-error | nyxus | reference | 32 | +0 |
| baseline → optimized | rows-hint-initial | nyxus | reference | 32 | +0 |
| baseline → optimized | rows-hint-partial | nyxus | reference | 32 | +0 |
| baseline → optimized | rows-hint-filter | nyxus | reference | 32 | +0 |
| baseline → optimized | rows-hint-exhausted | nyxus | reference | 32 | +0 |
| baseline → optimized | lookup-hint-initial | nyxus | reference | 32 | +0 |
| baseline → optimized | lookup-hint-partial | nyxus | reference | 32 | +0 |
| baseline → optimized | lookup-hint-filter | nyxus | reference | 32 | +0 |
| baseline → optimized | lookup-hint-exhausted | nyxus | reference | 32 | +0 |
| baseline → optimized | entries-hint-initial | nyxus | reference | 32 | +0 |
| baseline → optimized | entries-hint-partial | nyxus | reference | 32 | +0 |
| baseline → optimized | entries-hint-filter | nyxus | reference | 32 | +0 |
| baseline → optimized | entries-hint-exhausted | nyxus | reference | 32 | +0 |
| baseline → optimized | index-view | nyxus | reference | 32 | +0 |
| baseline → optimized | query-view | nyxus | reference | 32 | +0 |
| baseline → optimized | custom-query | nyxus | reference | 32 | +0 |
| baseline → optimized | index-length | nyxus | reference | 32 | +0 |
| baseline → optimized | index-length | nyxus | reference | 1024 | +0 |
| baseline → optimized | index-length-zero | nyxus | reference | 32 | +0 |
| baseline → optimized | index-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | index-empty | nyxus | reference | 1024 | +0 |
| baseline → optimized | index-empty-zero | nyxus | reference | 32 | +0 |
| baseline → optimized | index-first-hit | nyxus | reference | 32 | +0 |
| baseline → optimized | index-first-miss | nyxus | reference | 32 | +0 |
| baseline → optimized | index-first-name | nyxus | reference | 32 | +0 |
| baseline → optimized | index-scan-score | nyxus | reference | 32 | +0 |
| baseline → optimized | index-scan-score | nyxus | reference | 1024 | +0 |
| baseline → optimized | index-scan-zero | nyxus | reference | 32 | +0 |
| baseline → optimized | index-scan-country-after | nyxus | reference | 32 | +0 |
| baseline → optimized | index-scan-text | nyxus | reference | 32 | +0 |
| baseline → optimized | index-scan-bounds | nyxus | reference | 32 | +0 |
| baseline → optimized | index-scan-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | entries-score | nyxus | reference | 32 | +0 |
| baseline → optimized | entries-score | nyxus | reference | 1024 | +0 |
| baseline → optimized | entries-zero | nyxus | reference | 32 | +0 |
| baseline → optimized | entries-country-after | nyxus | reference | 32 | +0 |
| baseline → optimized | entries-text | nyxus | reference | 32 | +0 |
| baseline → optimized | entries-bounds | nyxus | reference | 32 | +0 |
| baseline → optimized | entries-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | index-rows-score | nyxus | reference | 32 | +0 |
| baseline → optimized | index-rows-score | nyxus | reference | 1024 | +0 |
| baseline → optimized | index-rows-zero | nyxus | reference | 32 | +0 |
| baseline → optimized | index-rows-country-after | nyxus | reference | 32 | +0 |
| baseline → optimized | index-rows-text | nyxus | reference | 32 | +0 |
| baseline → optimized | index-rows-bounds | nyxus | reference | 32 | +0 |
| baseline → optimized | index-rows-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | descending-tie-order | nyxus | reference | 32 | +0 |
| baseline → optimized | composite-range | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-table-0 | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-table-0 | nyxus | reference | 1024 | +0 |
| baseline → optimized | insert-table-1 | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-table-2 | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-table-2 | nyxus | reference | 1024 | +0 |
| baseline → optimized | insert-table-3 | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-table-4 | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-table-10 | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-table-11 | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-four-minimum | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-duplicate | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-invalid-age | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-long-name | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-unique | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-sparse-absent | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-missing-parent | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-bad-canonical-null | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-self-reference | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-same | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-score-only | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-score-only | nyxus | reference | 1024 | +0 |
| baseline → optimized | replace-all-indexes | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-missing | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-invalid | nyxus | reference | 32 | +0 |
| baseline → optimized | upsert-same | nyxus | reference | 32 | +0 |
| baseline → optimized | upsert-score-only | nyxus | reference | 32 | +0 |
| baseline → optimized | upsert-score-only | nyxus | reference | 1024 | +0 |
| baseline → optimized | upsert-all-indexes | nyxus | reference | 32 | +0 |
| baseline → optimized | upsert-missing | nyxus | reference | 32 | +0 |
| baseline → optimized | upsert-invalid | nyxus | reference | 32 | +0 |
| baseline → optimized | update-same | nyxus | reference | 32 | +0 |
| baseline → optimized | update-score-only | nyxus | reference | 32 | +0 |
| baseline → optimized | update-score-only | nyxus | reference | 1024 | +0 |
| baseline → optimized | update-all-indexes | nyxus | reference | 32 | +0 |
| baseline → optimized | update-missing | nyxus | reference | 32 | +0 |
| baseline → optimized | update-invalid | nyxus | reference | 32 | +0 |
| baseline → optimized | update-factory-refusal | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-unique-refusal | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-sparse-absence | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-sparse-presence | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-batch-0 | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-batch-1 | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-batch-16 | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-batch-100 | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-batch-failure-0 | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-batch-failure-7 | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-batch-failure-15 | nyxus | reference | 32 | +0 |
| baseline → optimized | insert-batch-suffix | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-batch-0 | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-batch-1 | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-batch-16 | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-batch-100 | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-batch-failure-0 | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-batch-failure-7 | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-batch-failure-15 | nyxus | reference | 32 | +0 |
| baseline → optimized | replace-batch-suffix | nyxus | reference | 32 | +0 |
| baseline → optimized | upsert-batch-0 | nyxus | reference | 32 | +0 |
| baseline → optimized | upsert-batch-1 | nyxus | reference | 32 | +0 |
| baseline → optimized | upsert-batch-16 | nyxus | reference | 32 | +0 |
| baseline → optimized | upsert-batch-100 | nyxus | reference | 32 | +0 |
| baseline → optimized | upsert-batch-failure-0 | nyxus | reference | 32 | +0 |
| baseline → optimized | upsert-batch-failure-7 | nyxus | reference | 32 | +0 |
| baseline → optimized | upsert-batch-failure-15 | nyxus | reference | 32 | +0 |
| baseline → optimized | upsert-batch-suffix | nyxus | reference | 32 | +0 |
| baseline → optimized | atomic-success | nyxus | reference | 32 | +0 |
| baseline → optimized | atomic-late-refusal | nyxus | reference | 32 | +0 |
| baseline → optimized | atomic-explicit-trap | nyxus | reference | 32 | +0 |
| baseline → optimized | atomic-factory-trap | nyxus | reference | 32 | +0 |
| baseline → optimized | remove-existing | nyxus | reference | 32 | +0 |
| baseline → optimized | remove-existing | nyxus | reference | 1024 | +0 |
| baseline → optimized | remove-missing | nyxus | reference | 32 | +0 |
| baseline → optimized | remove-effects-existing | nyxus | reference | 32 | +0 |
| baseline → optimized | remove-effects-existing | nyxus | reference | 1024 | +0 |
| baseline → optimized | remove-effects-missing | nyxus | reference | 32 | +0 |
| baseline → optimized | remove-many-two | nyxus | reference | 32 | +0 |
| baseline → optimized | remove-many-duplicates | nyxus | reference | 32 | +0 |
| baseline → optimized | remove-many-missing | nyxus | reference | 32 | +0 |
| baseline → optimized | clear-table | nyxus | reference | 32 | +0 |
| baseline → optimized | clear-table | nyxus | reference | 1024 | +0 |
| baseline → optimized | clear-table-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | clear-table-zero-rows | nyxus | reference | 32 | +0 |
| baseline → optimized | clear-table-zero-edges | nyxus | reference | 32 | +0 |
| baseline → optimized | clear-table-zero-bytes | nyxus | reference | 32 | +0 |
| baseline → optimized | clear-table-bound-rows | nyxus | reference | 32 | +0 |
| baseline → optimized | clear-table-bound-bytes | nyxus | reference | 32 | +0 |
| baseline → optimized | clear-all | nyxus | reference | 32 | +0 |
| baseline → optimized | clear-all | nyxus | reference | 1024 | +0 |
| baseline → optimized | clear-all-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | clear-all-zero-rows | nyxus | reference | 32 | +0 |
| baseline → optimized | clear-all-zero-bytes | nyxus | reference | 32 | +0 |
| baseline → optimized | clear-all-bound-rows | nyxus | reference | 32 | +0 |
| baseline → optimized | clear-all-bound-bytes | nyxus | reference | 32 | +0 |
| baseline → optimized | relationship-cascade | nyxus | reference | 32 | +0 |
| baseline → optimized | relationship-restrict | nyxus | reference | 32 | +0 |
| baseline → optimized | relationship-null | nyxus | reference | 32 | +0 |
| baseline → optimized | relationship-null-conflict | nyxus | reference | 32 | +0 |
| baseline → optimized | relationship-null-grouped | nyxus | reference | 32 | +0 |
| baseline → optimized | relationship-null-alias | nyxus | reference | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-rows | nyxus | reference | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-edges | nyxus | reference | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-bytes | nyxus | reference | 32 | +0 |
| baseline → optimized | relationship-cycle-diamond | nyxus | reference | 32 | +0 |
| baseline → optimized | bind-full-world | nyxus | reference | 32 | +0 |
| baseline → optimized | create-attach-bind | nyxus | reference | 32 | +0 |
| baseline → optimized | planner-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | planner-cascade | nyxus | reference | 32 | +0 |
| baseline → optimized | planner-restrict | nyxus | reference | 32 | +0 |
| baseline → optimized | planner-null | nyxus | reference | 32 | +0 |
| baseline → optimized | plan-accessors-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | plan-accessors-cascade | nyxus | reference | 32 | +0 |
| baseline → optimized | plan-accessors-restrict | nyxus | reference | 32 | +0 |
| baseline → optimized | plan-accessors-null | nyxus | reference | 32 | +0 |
| baseline → optimized | text-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | text-valid | nyxus | reference | 32 | +0 |
| baseline → optimized | text-utf8-full | nyxus | reference | 32 | +0 |
| baseline → optimized | text-overlength | nyxus | reference | 32 | +0 |
| baseline → optimized | key-codec | nyxus | reference | 32 | +0 |
| baseline → optimized | owning-projected | nyxus | reference | 32 | +0 |
| baseline → optimized | owning-body | nyxus | reference | 32 | +0 |
| baseline → optimized | owning-contains | nyxus | reference | 32 | +0 |
| baseline → optimized | owning-replace | nyxus | reference | 32 | +0 |
| baseline → optimized | component-primary-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | component-primary | nyxus | reference | 32 | +0 |
| baseline → optimized | component-primary | nyxus | reference | 1024 | +0 |
| baseline → optimized | component-composed-five-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | component-composed-five | nyxus | reference | 32 | +0 |
| baseline → optimized | component-composed-five | nyxus | reference | 1024 | +0 |
| baseline → optimized | component-validation | nyxus | reference | 32 | +0 |
| baseline → optimized | component-projections | nyxus | reference | 32 | +0 |
| baseline → optimized | component-index-0-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | component-index-0 | nyxus | reference | 32 | +0 |
| baseline → optimized | component-index-0 | nyxus | reference | 1024 | +0 |
| baseline → optimized | component-index-1-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | component-index-1 | nyxus | reference | 32 | +0 |
| baseline → optimized | component-index-1 | nyxus | reference | 1024 | +0 |
| baseline → optimized | component-index-2-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | component-index-2 | nyxus | reference | 32 | +0 |
| baseline → optimized | component-index-2 | nyxus | reference | 1024 | +0 |
| baseline → optimized | component-index-3-empty | nyxus | reference | 32 | +0 |
| baseline → optimized | component-index-3 | nyxus | reference | 32 | +0 |
| baseline → optimized | component-index-3 | nyxus | reference | 1024 | +0 |
| baseline → optimized | component-unique-map | nyxus | reference | 32 | +0 |
| baseline → optimized | component-unique-set | nyxus | reference | 32 | +0 |
| baseline → optimized | component-sorted-build | nyxus | reference | 32 | +0 |
| baseline → optimized | migration-12 | nyxus | reference | 32 | +0 |
| baseline → optimized | migration-20 | nyxus | reference | 32 | +0 |
| baseline → optimized | migration-20 | nyxus | reference | 1024 | +0 |
| baseline → optimized | migration-21 | nyxus | reference | 32 | +0 |
| baseline → optimized | migration-21 | nyxus | reference | 1024 | +0 |
| baseline → optimized | migration-22 | nyxus | reference | 32 | +0 |
| baseline → optimized | migration-22 | nyxus | reference | 1024 | +0 |
| baseline → optimized | migration-23 | nyxus | reference | 32 | +0 |
| baseline → optimized | migration-24 | nyxus | reference | 32 | +0 |
| baseline → optimized | migration-24 | nyxus | reference | 1024 | +0 |
| baseline → optimized | migration-26 | nyxus | reference | 32 | +0 |
| baseline → optimized | migration-bad-final-parent | nyxus | reference | 32 | +0 |
| baseline → optimized | migration-bad-final-parent | nyxus | reference | 1024 | +0 |
| baseline → optimized | migration-late-trap | nyxus | reference | 32 | +0 |
| baseline → optimized | migration-late-trap | nyxus | reference | 1024 | +0 |
| baseline → optimized | migration-mapper-refusal | nyxus | reference | 32 | +0 |
| baseline → optimized | migration-mapper-refusal | nyxus | reference | 1024 | +0 |
| baseline → optimized | remove-missing-tiny-byte-budget | nyxus | reference | 32 | +0 |
| baseline → optimized | remove-present-tiny-byte-budget | nyxus | reference | 32 | +0 |
| baseline → optimized | remove-effects-missing-tiny-byte-budget | nyxus | reference | 32 | +0 |
| baseline → optimized | remove-effects-present-tiny-byte-budget | nyxus | reference | 32 | +0 |
| baseline → optimized | frame-hit | nyxus | flat | 32 | +0 |
| baseline → optimized | frame-hit | nyxus | flat | 1024 | +0 |
| baseline → optimized | read-empty-hit | nyxus | flat | 32 | +0 |
| baseline → optimized | read-empty-hit | nyxus | flat | 1024 | +0 |
| baseline → optimized | db-with-row-hit | nyxus | flat | 32 | +0 |
| baseline → optimized | db-with-row-hit | nyxus | flat | 1024 | +0 |
| baseline → optimized | db-with-row-miss | nyxus | flat | 32 | +0 |
| baseline → optimized | table-with-row-hit | nyxus | flat | 32 | +0 |
| baseline → optimized | table-with-row-hit | nyxus | flat | 1024 | +0 |
| baseline → optimized | table-with-row-miss | nyxus | flat | 32 | +0 |
| baseline → optimized | db-contains-hit | nyxus | flat | 32 | +0 |
| baseline → optimized | db-contains-hit | nyxus | flat | 1024 | +0 |
| baseline → optimized | db-contains-miss | nyxus | flat | 32 | +0 |
| baseline → optimized | table-contains-hit | nyxus | flat | 32 | +0 |
| baseline → optimized | table-contains-hit | nyxus | flat | 1024 | +0 |
| baseline → optimized | table-contains-miss | nyxus | flat | 32 | +0 |
| baseline → optimized | length-nonempty | nyxus | flat | 32 | +0 |
| baseline → optimized | length-nonempty | nyxus | flat | 1024 | +0 |
| baseline → optimized | length-zero | nyxus | flat | 32 | +0 |
| baseline → optimized | empty-nonempty | nyxus | flat | 32 | +0 |
| baseline → optimized | empty-nonempty | nyxus | flat | 1024 | +0 |
| baseline → optimized | empty-zero | nyxus | flat | 32 | +0 |
| baseline → optimized | scan-keys-all | nyxus | flat | 32 | +0 |
| baseline → optimized | scan-keys-all | nyxus | flat | 1024 | +0 |
| baseline → optimized | scan-keys-zero | nyxus | flat | 32 | +0 |
| baseline → optimized | scan-keys-bounded | nyxus | flat | 32 | +0 |
| baseline → optimized | scan-keys-after | nyxus | flat | 32 | +0 |
| baseline → optimized | scan-keys-reversed | nyxus | flat | 32 | +0 |
| baseline → optimized | scan-keys-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | scan-keys-bad-kind | nyxus | flat | 32 | +0 |
| baseline → optimized | rows-all | nyxus | flat | 32 | +0 |
| baseline → optimized | rows-all | nyxus | flat | 1024 | +0 |
| baseline → optimized | rows-prefix | nyxus | flat | 32 | +0 |
| baseline → optimized | rows-zero | nyxus | flat | 32 | +0 |
| baseline → optimized | rows-filter | nyxus | flat | 32 | +0 |
| baseline → optimized | rows-mapper-first | nyxus | flat | 32 | +0 |
| baseline → optimized | rows-mapper-third | nyxus | flat | 32 | +0 |
| baseline → optimized | rows-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | rows-bounded | nyxus | flat | 32 | +0 |
| baseline → optimized | visit-all | nyxus | flat | 32 | +0 |
| baseline → optimized | visit-all | nyxus | flat | 1024 | +0 |
| baseline → optimized | visit-prefix | nyxus | flat | 32 | +0 |
| baseline → optimized | visit-zero | nyxus | flat | 32 | +0 |
| baseline → optimized | visit-filter | nyxus | flat | 32 | +0 |
| baseline → optimized | visit-mapper-first | nyxus | flat | 32 | +0 |
| baseline → optimized | visit-mapper-third | nyxus | flat | 32 | +0 |
| baseline → optimized | visit-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | visit-bounded | nyxus | flat | 32 | +0 |
| baseline → optimized | lookup-ordered | nyxus | flat | 32 | +0 |
| baseline → optimized | lookup-prefix | nyxus | flat | 32 | +0 |
| baseline → optimized | lookup-take | nyxus | flat | 32 | +0 |
| baseline → optimized | lookup-zero | nyxus | flat | 32 | +0 |
| baseline → optimized | lookup-filter | nyxus | flat | 32 | +0 |
| baseline → optimized | lookup-error | nyxus | flat | 32 | +0 |
| baseline → optimized | rows-hint-initial | nyxus | flat | 32 | +0 |
| baseline → optimized | rows-hint-partial | nyxus | flat | 32 | +0 |
| baseline → optimized | rows-hint-filter | nyxus | flat | 32 | +0 |
| baseline → optimized | rows-hint-exhausted | nyxus | flat | 32 | +0 |
| baseline → optimized | lookup-hint-initial | nyxus | flat | 32 | +0 |
| baseline → optimized | lookup-hint-partial | nyxus | flat | 32 | +0 |
| baseline → optimized | lookup-hint-filter | nyxus | flat | 32 | +0 |
| baseline → optimized | lookup-hint-exhausted | nyxus | flat | 32 | +0 |
| baseline → optimized | entries-hint-initial | nyxus | flat | 32 | +0 |
| baseline → optimized | entries-hint-partial | nyxus | flat | 32 | +0 |
| baseline → optimized | entries-hint-filter | nyxus | flat | 32 | +0 |
| baseline → optimized | entries-hint-exhausted | nyxus | flat | 32 | +0 |
| baseline → optimized | index-view | nyxus | flat | 32 | +0 |
| baseline → optimized | query-view | nyxus | flat | 32 | +0 |
| baseline → optimized | custom-query | nyxus | flat | 32 | +0 |
| baseline → optimized | index-length | nyxus | flat | 32 | +0 |
| baseline → optimized | index-length | nyxus | flat | 1024 | +0 |
| baseline → optimized | index-length-zero | nyxus | flat | 32 | +0 |
| baseline → optimized | index-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | index-empty | nyxus | flat | 1024 | +0 |
| baseline → optimized | index-empty-zero | nyxus | flat | 32 | +0 |
| baseline → optimized | index-first-hit | nyxus | flat | 32 | +0 |
| baseline → optimized | index-first-miss | nyxus | flat | 32 | +0 |
| baseline → optimized | index-first-name | nyxus | flat | 32 | +0 |
| baseline → optimized | index-scan-score | nyxus | flat | 32 | +0 |
| baseline → optimized | index-scan-score | nyxus | flat | 1024 | +0 |
| baseline → optimized | index-scan-zero | nyxus | flat | 32 | +0 |
| baseline → optimized | index-scan-country-after | nyxus | flat | 32 | +0 |
| baseline → optimized | index-scan-text | nyxus | flat | 32 | +0 |
| baseline → optimized | index-scan-bounds | nyxus | flat | 32 | +0 |
| baseline → optimized | index-scan-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | entries-score | nyxus | flat | 32 | +0 |
| baseline → optimized | entries-score | nyxus | flat | 1024 | +0 |
| baseline → optimized | entries-zero | nyxus | flat | 32 | +0 |
| baseline → optimized | entries-country-after | nyxus | flat | 32 | +0 |
| baseline → optimized | entries-text | nyxus | flat | 32 | +0 |
| baseline → optimized | entries-bounds | nyxus | flat | 32 | +0 |
| baseline → optimized | entries-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | index-rows-score | nyxus | flat | 32 | +0 |
| baseline → optimized | index-rows-score | nyxus | flat | 1024 | +0 |
| baseline → optimized | index-rows-zero | nyxus | flat | 32 | +0 |
| baseline → optimized | index-rows-country-after | nyxus | flat | 32 | +0 |
| baseline → optimized | index-rows-text | nyxus | flat | 32 | +0 |
| baseline → optimized | index-rows-bounds | nyxus | flat | 32 | +0 |
| baseline → optimized | index-rows-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | descending-tie-order | nyxus | flat | 32 | +0 |
| baseline → optimized | composite-range | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-table-0 | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-table-0 | nyxus | flat | 1024 | +0 |
| baseline → optimized | insert-table-1 | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-table-2 | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-table-2 | nyxus | flat | 1024 | +0 |
| baseline → optimized | insert-table-3 | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-table-4 | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-table-10 | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-table-11 | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-four-minimum | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-duplicate | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-invalid-age | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-long-name | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-unique | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-sparse-absent | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-missing-parent | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-bad-canonical-null | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-self-reference | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-same | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-score-only | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-score-only | nyxus | flat | 1024 | +0 |
| baseline → optimized | replace-all-indexes | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-missing | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-invalid | nyxus | flat | 32 | +0 |
| baseline → optimized | upsert-same | nyxus | flat | 32 | +0 |
| baseline → optimized | upsert-score-only | nyxus | flat | 32 | +0 |
| baseline → optimized | upsert-score-only | nyxus | flat | 1024 | +0 |
| baseline → optimized | upsert-all-indexes | nyxus | flat | 32 | +0 |
| baseline → optimized | upsert-missing | nyxus | flat | 32 | +0 |
| baseline → optimized | upsert-invalid | nyxus | flat | 32 | +0 |
| baseline → optimized | update-same | nyxus | flat | 32 | +0 |
| baseline → optimized | update-score-only | nyxus | flat | 32 | +0 |
| baseline → optimized | update-score-only | nyxus | flat | 1024 | +0 |
| baseline → optimized | update-all-indexes | nyxus | flat | 32 | +0 |
| baseline → optimized | update-missing | nyxus | flat | 32 | +0 |
| baseline → optimized | update-invalid | nyxus | flat | 32 | +0 |
| baseline → optimized | update-factory-refusal | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-unique-refusal | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-sparse-absence | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-sparse-presence | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-batch-0 | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-batch-1 | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-batch-16 | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-batch-100 | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-batch-failure-0 | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-batch-failure-7 | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-batch-failure-15 | nyxus | flat | 32 | +0 |
| baseline → optimized | insert-batch-suffix | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-batch-0 | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-batch-1 | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-batch-16 | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-batch-100 | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-batch-failure-0 | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-batch-failure-7 | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-batch-failure-15 | nyxus | flat | 32 | +0 |
| baseline → optimized | replace-batch-suffix | nyxus | flat | 32 | +0 |
| baseline → optimized | upsert-batch-0 | nyxus | flat | 32 | +0 |
| baseline → optimized | upsert-batch-1 | nyxus | flat | 32 | +0 |
| baseline → optimized | upsert-batch-16 | nyxus | flat | 32 | +0 |
| baseline → optimized | upsert-batch-100 | nyxus | flat | 32 | +0 |
| baseline → optimized | upsert-batch-failure-0 | nyxus | flat | 32 | +0 |
| baseline → optimized | upsert-batch-failure-7 | nyxus | flat | 32 | +0 |
| baseline → optimized | upsert-batch-failure-15 | nyxus | flat | 32 | +0 |
| baseline → optimized | upsert-batch-suffix | nyxus | flat | 32 | +0 |
| baseline → optimized | atomic-success | nyxus | flat | 32 | +0 |
| baseline → optimized | atomic-late-refusal | nyxus | flat | 32 | +0 |
| baseline → optimized | atomic-explicit-trap | nyxus | flat | 32 | +0 |
| baseline → optimized | atomic-factory-trap | nyxus | flat | 32 | +0 |
| baseline → optimized | remove-existing | nyxus | flat | 32 | +0 |
| baseline → optimized | remove-existing | nyxus | flat | 1024 | +0 |
| baseline → optimized | remove-missing | nyxus | flat | 32 | +0 |
| baseline → optimized | remove-effects-existing | nyxus | flat | 32 | +0 |
| baseline → optimized | remove-effects-existing | nyxus | flat | 1024 | +0 |
| baseline → optimized | remove-effects-missing | nyxus | flat | 32 | +0 |
| baseline → optimized | remove-many-two | nyxus | flat | 32 | +0 |
| baseline → optimized | remove-many-duplicates | nyxus | flat | 32 | +0 |
| baseline → optimized | remove-many-missing | nyxus | flat | 32 | +0 |
| baseline → optimized | clear-table | nyxus | flat | 32 | +0 |
| baseline → optimized | clear-table | nyxus | flat | 1024 | +0 |
| baseline → optimized | clear-table-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | clear-table-zero-rows | nyxus | flat | 32 | +0 |
| baseline → optimized | clear-table-zero-edges | nyxus | flat | 32 | +0 |
| baseline → optimized | clear-table-zero-bytes | nyxus | flat | 32 | +0 |
| baseline → optimized | clear-table-bound-rows | nyxus | flat | 32 | +0 |
| baseline → optimized | clear-table-bound-bytes | nyxus | flat | 32 | +0 |
| baseline → optimized | clear-all | nyxus | flat | 32 | +0 |
| baseline → optimized | clear-all | nyxus | flat | 1024 | +0 |
| baseline → optimized | clear-all-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | clear-all-zero-rows | nyxus | flat | 32 | +0 |
| baseline → optimized | clear-all-zero-bytes | nyxus | flat | 32 | +0 |
| baseline → optimized | clear-all-bound-rows | nyxus | flat | 32 | +0 |
| baseline → optimized | clear-all-bound-bytes | nyxus | flat | 32 | +0 |
| baseline → optimized | relationship-cascade | nyxus | flat | 32 | +0 |
| baseline → optimized | relationship-restrict | nyxus | flat | 32 | +0 |
| baseline → optimized | relationship-null | nyxus | flat | 32 | +0 |
| baseline → optimized | relationship-null-conflict | nyxus | flat | 32 | +0 |
| baseline → optimized | relationship-null-grouped | nyxus | flat | 32 | +0 |
| baseline → optimized | relationship-null-alias | nyxus | flat | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-rows | nyxus | flat | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-edges | nyxus | flat | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-bytes | nyxus | flat | 32 | +0 |
| baseline → optimized | relationship-cycle-diamond | nyxus | flat | 32 | +0 |
| baseline → optimized | bind-full-world | nyxus | flat | 32 | +0 |
| baseline → optimized | create-attach-bind | nyxus | flat | 32 | +0 |
| baseline → optimized | planner-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | planner-cascade | nyxus | flat | 32 | +0 |
| baseline → optimized | planner-restrict | nyxus | flat | 32 | +0 |
| baseline → optimized | planner-null | nyxus | flat | 32 | +0 |
| baseline → optimized | plan-accessors-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | plan-accessors-cascade | nyxus | flat | 32 | +0 |
| baseline → optimized | plan-accessors-restrict | nyxus | flat | 32 | +0 |
| baseline → optimized | plan-accessors-null | nyxus | flat | 32 | +0 |
| baseline → optimized | text-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | text-valid | nyxus | flat | 32 | +0 |
| baseline → optimized | text-utf8-full | nyxus | flat | 32 | +0 |
| baseline → optimized | text-overlength | nyxus | flat | 32 | +0 |
| baseline → optimized | key-codec | nyxus | flat | 32 | +0 |
| baseline → optimized | owning-projected | nyxus | flat | 32 | +0 |
| baseline → optimized | owning-body | nyxus | flat | 32 | +0 |
| baseline → optimized | owning-contains | nyxus | flat | 32 | +0 |
| baseline → optimized | owning-replace | nyxus | flat | 32 | +0 |
| baseline → optimized | component-primary-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | component-primary | nyxus | flat | 32 | +0 |
| baseline → optimized | component-primary | nyxus | flat | 1024 | +0 |
| baseline → optimized | component-composed-five-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | component-composed-five | nyxus | flat | 32 | +0 |
| baseline → optimized | component-composed-five | nyxus | flat | 1024 | +0 |
| baseline → optimized | component-validation | nyxus | flat | 32 | +0 |
| baseline → optimized | component-projections | nyxus | flat | 32 | +0 |
| baseline → optimized | component-index-0-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | component-index-0 | nyxus | flat | 32 | +0 |
| baseline → optimized | component-index-0 | nyxus | flat | 1024 | +0 |
| baseline → optimized | component-index-1-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | component-index-1 | nyxus | flat | 32 | +0 |
| baseline → optimized | component-index-1 | nyxus | flat | 1024 | +0 |
| baseline → optimized | component-index-2-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | component-index-2 | nyxus | flat | 32 | +0 |
| baseline → optimized | component-index-2 | nyxus | flat | 1024 | +0 |
| baseline → optimized | component-index-3-empty | nyxus | flat | 32 | +0 |
| baseline → optimized | component-index-3 | nyxus | flat | 32 | +0 |
| baseline → optimized | component-index-3 | nyxus | flat | 1024 | +0 |
| baseline → optimized | component-unique-map | nyxus | flat | 32 | +0 |
| baseline → optimized | component-unique-set | nyxus | flat | 32 | +0 |
| baseline → optimized | component-sorted-build | nyxus | flat | 32 | +0 |
| baseline → optimized | migration-12 | nyxus | flat | 32 | +0 |
| baseline → optimized | migration-20 | nyxus | flat | 32 | +0 |
| baseline → optimized | migration-20 | nyxus | flat | 1024 | +0 |
| baseline → optimized | migration-21 | nyxus | flat | 32 | +0 |
| baseline → optimized | migration-21 | nyxus | flat | 1024 | +0 |
| baseline → optimized | migration-22 | nyxus | flat | 32 | +0 |
| baseline → optimized | migration-22 | nyxus | flat | 1024 | +0 |
| baseline → optimized | migration-23 | nyxus | flat | 32 | +0 |
| baseline → optimized | migration-24 | nyxus | flat | 32 | +0 |
| baseline → optimized | migration-24 | nyxus | flat | 1024 | +0 |
| baseline → optimized | migration-26 | nyxus | flat | 32 | +0 |
| baseline → optimized | migration-bad-final-parent | nyxus | flat | 32 | +0 |
| baseline → optimized | migration-bad-final-parent | nyxus | flat | 1024 | +0 |
| baseline → optimized | migration-late-trap | nyxus | flat | 32 | +0 |
| baseline → optimized | migration-late-trap | nyxus | flat | 1024 | +0 |
| baseline → optimized | migration-mapper-refusal | nyxus | flat | 32 | +0 |
| baseline → optimized | migration-mapper-refusal | nyxus | flat | 1024 | +0 |
| baseline → optimized | remove-missing-tiny-byte-budget | nyxus | flat | 32 | +0 |
| baseline → optimized | remove-present-tiny-byte-budget | nyxus | flat | 32 | +0 |
| baseline → optimized | remove-effects-missing-tiny-byte-budget | nyxus | flat | 32 | +0 |
| baseline → optimized | remove-effects-present-tiny-byte-budget | nyxus | flat | 32 | +0 |
| baseline → optimized | frame-hit | hylix | reference | 32 | +0 |
| baseline → optimized | frame-hit | hylix | reference | 1024 | +0 |
| baseline → optimized | read-empty-hit | hylix | reference | 32 | +0 |
| baseline → optimized | read-empty-hit | hylix | reference | 1024 | +0 |
| baseline → optimized | db-with-row-hit | hylix | reference | 32 | +0 |
| baseline → optimized | db-with-row-hit | hylix | reference | 1024 | +0 |
| baseline → optimized | db-with-row-miss | hylix | reference | 32 | +0 |
| baseline → optimized | table-with-row-hit | hylix | reference | 32 | +0 |
| baseline → optimized | table-with-row-hit | hylix | reference | 1024 | +0 |
| baseline → optimized | table-with-row-miss | hylix | reference | 32 | +0 |
| baseline → optimized | db-contains-hit | hylix | reference | 32 | +0 |
| baseline → optimized | db-contains-hit | hylix | reference | 1024 | +0 |
| baseline → optimized | db-contains-miss | hylix | reference | 32 | +0 |
| baseline → optimized | table-contains-hit | hylix | reference | 32 | +0 |
| baseline → optimized | table-contains-hit | hylix | reference | 1024 | +0 |
| baseline → optimized | table-contains-miss | hylix | reference | 32 | +0 |
| baseline → optimized | length-nonempty | hylix | reference | 32 | +0 |
| baseline → optimized | length-nonempty | hylix | reference | 1024 | +0 |
| baseline → optimized | length-zero | hylix | reference | 32 | +0 |
| baseline → optimized | empty-nonempty | hylix | reference | 32 | +0 |
| baseline → optimized | empty-nonempty | hylix | reference | 1024 | +0 |
| baseline → optimized | empty-zero | hylix | reference | 32 | +0 |
| baseline → optimized | scan-keys-all | hylix | reference | 32 | +0 |
| baseline → optimized | scan-keys-all | hylix | reference | 1024 | +0 |
| baseline → optimized | scan-keys-zero | hylix | reference | 32 | +0 |
| baseline → optimized | scan-keys-bounded | hylix | reference | 32 | +0 |
| baseline → optimized | scan-keys-after | hylix | reference | 32 | +0 |
| baseline → optimized | scan-keys-reversed | hylix | reference | 32 | +0 |
| baseline → optimized | scan-keys-empty | hylix | reference | 32 | +0 |
| baseline → optimized | scan-keys-bad-kind | hylix | reference | 32 | +0 |
| baseline → optimized | rows-all | hylix | reference | 32 | +0 |
| baseline → optimized | rows-all | hylix | reference | 1024 | +0 |
| baseline → optimized | rows-prefix | hylix | reference | 32 | +0 |
| baseline → optimized | rows-zero | hylix | reference | 32 | +0 |
| baseline → optimized | rows-filter | hylix | reference | 32 | +0 |
| baseline → optimized | rows-mapper-first | hylix | reference | 32 | +0 |
| baseline → optimized | rows-mapper-third | hylix | reference | 32 | +0 |
| baseline → optimized | rows-empty | hylix | reference | 32 | +0 |
| baseline → optimized | rows-bounded | hylix | reference | 32 | +0 |
| baseline → optimized | visit-all | hylix | reference | 32 | +0 |
| baseline → optimized | visit-all | hylix | reference | 1024 | +0 |
| baseline → optimized | visit-prefix | hylix | reference | 32 | +0 |
| baseline → optimized | visit-zero | hylix | reference | 32 | +0 |
| baseline → optimized | visit-filter | hylix | reference | 32 | +0 |
| baseline → optimized | visit-mapper-first | hylix | reference | 32 | +0 |
| baseline → optimized | visit-mapper-third | hylix | reference | 32 | +0 |
| baseline → optimized | visit-empty | hylix | reference | 32 | +0 |
| baseline → optimized | visit-bounded | hylix | reference | 32 | +0 |
| baseline → optimized | lookup-ordered | hylix | reference | 32 | +0 |
| baseline → optimized | lookup-prefix | hylix | reference | 32 | +0 |
| baseline → optimized | lookup-take | hylix | reference | 32 | +0 |
| baseline → optimized | lookup-zero | hylix | reference | 32 | +0 |
| baseline → optimized | lookup-filter | hylix | reference | 32 | +0 |
| baseline → optimized | lookup-error | hylix | reference | 32 | +0 |
| baseline → optimized | rows-hint-initial | hylix | reference | 32 | +0 |
| baseline → optimized | rows-hint-partial | hylix | reference | 32 | +0 |
| baseline → optimized | rows-hint-filter | hylix | reference | 32 | +0 |
| baseline → optimized | rows-hint-exhausted | hylix | reference | 32 | +0 |
| baseline → optimized | lookup-hint-initial | hylix | reference | 32 | +0 |
| baseline → optimized | lookup-hint-partial | hylix | reference | 32 | +0 |
| baseline → optimized | lookup-hint-filter | hylix | reference | 32 | +0 |
| baseline → optimized | lookup-hint-exhausted | hylix | reference | 32 | +0 |
| baseline → optimized | entries-hint-initial | hylix | reference | 32 | +0 |
| baseline → optimized | entries-hint-partial | hylix | reference | 32 | +0 |
| baseline → optimized | entries-hint-filter | hylix | reference | 32 | +0 |
| baseline → optimized | entries-hint-exhausted | hylix | reference | 32 | +0 |
| baseline → optimized | index-view | hylix | reference | 32 | +0 |
| baseline → optimized | query-view | hylix | reference | 32 | +0 |
| baseline → optimized | custom-query | hylix | reference | 32 | +0 |
| baseline → optimized | index-length | hylix | reference | 32 | +0 |
| baseline → optimized | index-length | hylix | reference | 1024 | +0 |
| baseline → optimized | index-length-zero | hylix | reference | 32 | +0 |
| baseline → optimized | index-empty | hylix | reference | 32 | +0 |
| baseline → optimized | index-empty | hylix | reference | 1024 | +0 |
| baseline → optimized | index-empty-zero | hylix | reference | 32 | +0 |
| baseline → optimized | index-first-hit | hylix | reference | 32 | +0 |
| baseline → optimized | index-first-miss | hylix | reference | 32 | +0 |
| baseline → optimized | index-first-name | hylix | reference | 32 | +0 |
| baseline → optimized | index-scan-score | hylix | reference | 32 | +0 |
| baseline → optimized | index-scan-score | hylix | reference | 1024 | +0 |
| baseline → optimized | index-scan-zero | hylix | reference | 32 | +0 |
| baseline → optimized | index-scan-country-after | hylix | reference | 32 | +0 |
| baseline → optimized | index-scan-text | hylix | reference | 32 | +0 |
| baseline → optimized | index-scan-bounds | hylix | reference | 32 | +0 |
| baseline → optimized | index-scan-empty | hylix | reference | 32 | +0 |
| baseline → optimized | entries-score | hylix | reference | 32 | +0 |
| baseline → optimized | entries-score | hylix | reference | 1024 | +0 |
| baseline → optimized | entries-zero | hylix | reference | 32 | +0 |
| baseline → optimized | entries-country-after | hylix | reference | 32 | +0 |
| baseline → optimized | entries-text | hylix | reference | 32 | +0 |
| baseline → optimized | entries-bounds | hylix | reference | 32 | +0 |
| baseline → optimized | entries-empty | hylix | reference | 32 | +0 |
| baseline → optimized | index-rows-score | hylix | reference | 32 | +0 |
| baseline → optimized | index-rows-score | hylix | reference | 1024 | +0 |
| baseline → optimized | index-rows-zero | hylix | reference | 32 | +0 |
| baseline → optimized | index-rows-country-after | hylix | reference | 32 | +0 |
| baseline → optimized | index-rows-text | hylix | reference | 32 | +0 |
| baseline → optimized | index-rows-bounds | hylix | reference | 32 | +0 |
| baseline → optimized | index-rows-empty | hylix | reference | 32 | +0 |
| baseline → optimized | descending-tie-order | hylix | reference | 32 | +0 |
| baseline → optimized | composite-range | hylix | reference | 32 | +0 |
| baseline → optimized | insert-table-0 | hylix | reference | 32 | +0 |
| baseline → optimized | insert-table-0 | hylix | reference | 1024 | +0 |
| baseline → optimized | insert-table-1 | hylix | reference | 32 | +0 |
| baseline → optimized | insert-table-2 | hylix | reference | 32 | +0 |
| baseline → optimized | insert-table-2 | hylix | reference | 1024 | +0 |
| baseline → optimized | insert-table-3 | hylix | reference | 32 | +0 |
| baseline → optimized | insert-table-4 | hylix | reference | 32 | +0 |
| baseline → optimized | insert-table-10 | hylix | reference | 32 | +0 |
| baseline → optimized | insert-table-11 | hylix | reference | 32 | +0 |
| baseline → optimized | insert-four-minimum | hylix | reference | 32 | +0 |
| baseline → optimized | insert-duplicate | hylix | reference | 32 | +0 |
| baseline → optimized | insert-invalid-age | hylix | reference | 32 | +0 |
| baseline → optimized | insert-long-name | hylix | reference | 32 | +0 |
| baseline → optimized | insert-unique | hylix | reference | 32 | +0 |
| baseline → optimized | insert-sparse-absent | hylix | reference | 32 | +0 |
| baseline → optimized | insert-missing-parent | hylix | reference | 32 | +0 |
| baseline → optimized | insert-bad-canonical-null | hylix | reference | 32 | +0 |
| baseline → optimized | insert-self-reference | hylix | reference | 32 | +0 |
| baseline → optimized | replace-same | hylix | reference | 32 | +0 |
| baseline → optimized | replace-score-only | hylix | reference | 32 | +0 |
| baseline → optimized | replace-score-only | hylix | reference | 1024 | +0 |
| baseline → optimized | replace-all-indexes | hylix | reference | 32 | +0 |
| baseline → optimized | replace-missing | hylix | reference | 32 | +0 |
| baseline → optimized | replace-invalid | hylix | reference | 32 | +0 |
| baseline → optimized | upsert-same | hylix | reference | 32 | +0 |
| baseline → optimized | upsert-score-only | hylix | reference | 32 | +0 |
| baseline → optimized | upsert-score-only | hylix | reference | 1024 | +0 |
| baseline → optimized | upsert-all-indexes | hylix | reference | 32 | +0 |
| baseline → optimized | upsert-missing | hylix | reference | 32 | +0 |
| baseline → optimized | upsert-invalid | hylix | reference | 32 | +0 |
| baseline → optimized | update-same | hylix | reference | 32 | +0 |
| baseline → optimized | update-score-only | hylix | reference | 32 | +0 |
| baseline → optimized | update-score-only | hylix | reference | 1024 | +0 |
| baseline → optimized | update-all-indexes | hylix | reference | 32 | +0 |
| baseline → optimized | update-missing | hylix | reference | 32 | +0 |
| baseline → optimized | update-invalid | hylix | reference | 32 | +0 |
| baseline → optimized | update-factory-refusal | hylix | reference | 32 | +0 |
| baseline → optimized | replace-unique-refusal | hylix | reference | 32 | +0 |
| baseline → optimized | replace-sparse-absence | hylix | reference | 32 | +0 |
| baseline → optimized | replace-sparse-presence | hylix | reference | 32 | +0 |
| baseline → optimized | insert-batch-0 | hylix | reference | 32 | +0 |
| baseline → optimized | insert-batch-1 | hylix | reference | 32 | +0 |
| baseline → optimized | insert-batch-16 | hylix | reference | 32 | +0 |
| baseline → optimized | insert-batch-100 | hylix | reference | 32 | +0 |
| baseline → optimized | insert-batch-failure-0 | hylix | reference | 32 | +0 |
| baseline → optimized | insert-batch-failure-7 | hylix | reference | 32 | +0 |
| baseline → optimized | insert-batch-failure-15 | hylix | reference | 32 | +0 |
| baseline → optimized | insert-batch-suffix | hylix | reference | 32 | +0 |
| baseline → optimized | replace-batch-0 | hylix | reference | 32 | +0 |
| baseline → optimized | replace-batch-1 | hylix | reference | 32 | +0 |
| baseline → optimized | replace-batch-16 | hylix | reference | 32 | +0 |
| baseline → optimized | replace-batch-100 | hylix | reference | 32 | +0 |
| baseline → optimized | replace-batch-failure-0 | hylix | reference | 32 | +0 |
| baseline → optimized | replace-batch-failure-7 | hylix | reference | 32 | +0 |
| baseline → optimized | replace-batch-failure-15 | hylix | reference | 32 | +0 |
| baseline → optimized | replace-batch-suffix | hylix | reference | 32 | +0 |
| baseline → optimized | upsert-batch-0 | hylix | reference | 32 | +0 |
| baseline → optimized | upsert-batch-1 | hylix | reference | 32 | +0 |
| baseline → optimized | upsert-batch-16 | hylix | reference | 32 | +0 |
| baseline → optimized | upsert-batch-100 | hylix | reference | 32 | +0 |
| baseline → optimized | upsert-batch-failure-0 | hylix | reference | 32 | +0 |
| baseline → optimized | upsert-batch-failure-7 | hylix | reference | 32 | +0 |
| baseline → optimized | upsert-batch-failure-15 | hylix | reference | 32 | +0 |
| baseline → optimized | upsert-batch-suffix | hylix | reference | 32 | +0 |
| baseline → optimized | atomic-success | hylix | reference | 32 | +0 |
| baseline → optimized | atomic-late-refusal | hylix | reference | 32 | +0 |
| baseline → optimized | atomic-explicit-trap | hylix | reference | 32 | +0 |
| baseline → optimized | atomic-factory-trap | hylix | reference | 32 | +0 |
| baseline → optimized | remove-existing | hylix | reference | 32 | +0 |
| baseline → optimized | remove-existing | hylix | reference | 1024 | +0 |
| baseline → optimized | remove-missing | hylix | reference | 32 | +0 |
| baseline → optimized | remove-effects-existing | hylix | reference | 32 | +0 |
| baseline → optimized | remove-effects-existing | hylix | reference | 1024 | +0 |
| baseline → optimized | remove-effects-missing | hylix | reference | 32 | +0 |
| baseline → optimized | remove-many-two | hylix | reference | 32 | +0 |
| baseline → optimized | remove-many-duplicates | hylix | reference | 32 | +0 |
| baseline → optimized | remove-many-missing | hylix | reference | 32 | +0 |
| baseline → optimized | clear-table | hylix | reference | 32 | +0 |
| baseline → optimized | clear-table | hylix | reference | 1024 | +0 |
| baseline → optimized | clear-table-empty | hylix | reference | 32 | +0 |
| baseline → optimized | clear-table-zero-rows | hylix | reference | 32 | +0 |
| baseline → optimized | clear-table-zero-edges | hylix | reference | 32 | +0 |
| baseline → optimized | clear-table-zero-bytes | hylix | reference | 32 | +0 |
| baseline → optimized | clear-table-bound-rows | hylix | reference | 32 | +0 |
| baseline → optimized | clear-table-bound-bytes | hylix | reference | 32 | +0 |
| baseline → optimized | clear-all | hylix | reference | 32 | +0 |
| baseline → optimized | clear-all | hylix | reference | 1024 | +0 |
| baseline → optimized | clear-all-empty | hylix | reference | 32 | +0 |
| baseline → optimized | clear-all-zero-rows | hylix | reference | 32 | +0 |
| baseline → optimized | clear-all-zero-bytes | hylix | reference | 32 | +0 |
| baseline → optimized | clear-all-bound-rows | hylix | reference | 32 | +0 |
| baseline → optimized | clear-all-bound-bytes | hylix | reference | 32 | +0 |
| baseline → optimized | relationship-cascade | hylix | reference | 32 | +0 |
| baseline → optimized | relationship-restrict | hylix | reference | 32 | +0 |
| baseline → optimized | relationship-null | hylix | reference | 32 | +0 |
| baseline → optimized | relationship-null-conflict | hylix | reference | 32 | +0 |
| baseline → optimized | relationship-null-grouped | hylix | reference | 32 | +0 |
| baseline → optimized | relationship-null-alias | hylix | reference | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-rows | hylix | reference | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-edges | hylix | reference | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-bytes | hylix | reference | 32 | +0 |
| baseline → optimized | relationship-cycle-diamond | hylix | reference | 32 | +0 |
| baseline → optimized | bind-full-world | hylix | reference | 32 | +0 |
| baseline → optimized | create-attach-bind | hylix | reference | 32 | +0 |
| baseline → optimized | planner-empty | hylix | reference | 32 | +0 |
| baseline → optimized | planner-cascade | hylix | reference | 32 | +0 |
| baseline → optimized | planner-restrict | hylix | reference | 32 | +0 |
| baseline → optimized | planner-null | hylix | reference | 32 | +0 |
| baseline → optimized | plan-accessors-empty | hylix | reference | 32 | +0 |
| baseline → optimized | plan-accessors-cascade | hylix | reference | 32 | +0 |
| baseline → optimized | plan-accessors-restrict | hylix | reference | 32 | +0 |
| baseline → optimized | plan-accessors-null | hylix | reference | 32 | +0 |
| baseline → optimized | text-empty | hylix | reference | 32 | +0 |
| baseline → optimized | text-valid | hylix | reference | 32 | +0 |
| baseline → optimized | text-utf8-full | hylix | reference | 32 | +0 |
| baseline → optimized | text-overlength | hylix | reference | 32 | +0 |
| baseline → optimized | key-codec | hylix | reference | 32 | +0 |
| baseline → optimized | owning-projected | hylix | reference | 32 | +0 |
| baseline → optimized | owning-body | hylix | reference | 32 | +0 |
| baseline → optimized | owning-contains | hylix | reference | 32 | +0 |
| baseline → optimized | owning-replace | hylix | reference | 32 | +0 |
| baseline → optimized | component-primary-empty | hylix | reference | 32 | +0 |
| baseline → optimized | component-primary | hylix | reference | 32 | +0 |
| baseline → optimized | component-primary | hylix | reference | 1024 | +0 |
| baseline → optimized | component-composed-five-empty | hylix | reference | 32 | +0 |
| baseline → optimized | component-composed-five | hylix | reference | 32 | +0 |
| baseline → optimized | component-composed-five | hylix | reference | 1024 | +0 |
| baseline → optimized | component-validation | hylix | reference | 32 | +0 |
| baseline → optimized | component-projections | hylix | reference | 32 | +0 |
| baseline → optimized | component-index-0-empty | hylix | reference | 32 | +0 |
| baseline → optimized | component-index-0 | hylix | reference | 32 | +0 |
| baseline → optimized | component-index-0 | hylix | reference | 1024 | +0 |
| baseline → optimized | component-index-1-empty | hylix | reference | 32 | +0 |
| baseline → optimized | component-index-1 | hylix | reference | 32 | +0 |
| baseline → optimized | component-index-1 | hylix | reference | 1024 | +0 |
| baseline → optimized | component-index-2-empty | hylix | reference | 32 | +0 |
| baseline → optimized | component-index-2 | hylix | reference | 32 | +0 |
| baseline → optimized | component-index-2 | hylix | reference | 1024 | +0 |
| baseline → optimized | component-index-3-empty | hylix | reference | 32 | +0 |
| baseline → optimized | component-index-3 | hylix | reference | 32 | +0 |
| baseline → optimized | component-index-3 | hylix | reference | 1024 | +0 |
| baseline → optimized | component-unique-map | hylix | reference | 32 | +0 |
| baseline → optimized | component-unique-set | hylix | reference | 32 | +0 |
| baseline → optimized | component-sorted-build | hylix | reference | 32 | +0 |
| baseline → optimized | migration-12 | hylix | reference | 32 | +0 |
| baseline → optimized | migration-20 | hylix | reference | 32 | +0 |
| baseline → optimized | migration-20 | hylix | reference | 1024 | +0 |
| baseline → optimized | migration-21 | hylix | reference | 32 | +0 |
| baseline → optimized | migration-21 | hylix | reference | 1024 | +0 |
| baseline → optimized | migration-22 | hylix | reference | 32 | +0 |
| baseline → optimized | migration-22 | hylix | reference | 1024 | +0 |
| baseline → optimized | migration-23 | hylix | reference | 32 | +0 |
| baseline → optimized | migration-24 | hylix | reference | 32 | +0 |
| baseline → optimized | migration-24 | hylix | reference | 1024 | +0 |
| baseline → optimized | migration-26 | hylix | reference | 32 | +0 |
| baseline → optimized | migration-bad-final-parent | hylix | reference | 32 | +0 |
| baseline → optimized | migration-bad-final-parent | hylix | reference | 1024 | +0 |
| baseline → optimized | migration-late-trap | hylix | reference | 32 | +0 |
| baseline → optimized | migration-late-trap | hylix | reference | 1024 | +0 |
| baseline → optimized | migration-mapper-refusal | hylix | reference | 32 | +0 |
| baseline → optimized | migration-mapper-refusal | hylix | reference | 1024 | +0 |
| baseline → optimized | remove-missing-tiny-byte-budget | hylix | reference | 32 | +0 |
| baseline → optimized | remove-present-tiny-byte-budget | hylix | reference | 32 | +0 |
| baseline → optimized | remove-effects-missing-tiny-byte-budget | hylix | reference | 32 | +0 |
| baseline → optimized | remove-effects-present-tiny-byte-budget | hylix | reference | 32 | +0 |
| baseline → optimized | frame-hit | hylix | flat | 32 | +0 |
| baseline → optimized | frame-hit | hylix | flat | 1024 | +0 |
| baseline → optimized | read-empty-hit | hylix | flat | 32 | +0 |
| baseline → optimized | read-empty-hit | hylix | flat | 1024 | +0 |
| baseline → optimized | db-with-row-hit | hylix | flat | 32 | +0 |
| baseline → optimized | db-with-row-hit | hylix | flat | 1024 | +0 |
| baseline → optimized | db-with-row-miss | hylix | flat | 32 | +0 |
| baseline → optimized | table-with-row-hit | hylix | flat | 32 | +0 |
| baseline → optimized | table-with-row-hit | hylix | flat | 1024 | +0 |
| baseline → optimized | table-with-row-miss | hylix | flat | 32 | +0 |
| baseline → optimized | db-contains-hit | hylix | flat | 32 | +0 |
| baseline → optimized | db-contains-hit | hylix | flat | 1024 | +0 |
| baseline → optimized | db-contains-miss | hylix | flat | 32 | +0 |
| baseline → optimized | table-contains-hit | hylix | flat | 32 | +0 |
| baseline → optimized | table-contains-hit | hylix | flat | 1024 | +0 |
| baseline → optimized | table-contains-miss | hylix | flat | 32 | +0 |
| baseline → optimized | length-nonempty | hylix | flat | 32 | +0 |
| baseline → optimized | length-nonempty | hylix | flat | 1024 | +0 |
| baseline → optimized | length-zero | hylix | flat | 32 | +0 |
| baseline → optimized | empty-nonempty | hylix | flat | 32 | +0 |
| baseline → optimized | empty-nonempty | hylix | flat | 1024 | +0 |
| baseline → optimized | empty-zero | hylix | flat | 32 | +0 |
| baseline → optimized | scan-keys-all | hylix | flat | 32 | +0 |
| baseline → optimized | scan-keys-all | hylix | flat | 1024 | +0 |
| baseline → optimized | scan-keys-zero | hylix | flat | 32 | +0 |
| baseline → optimized | scan-keys-bounded | hylix | flat | 32 | +0 |
| baseline → optimized | scan-keys-after | hylix | flat | 32 | +0 |
| baseline → optimized | scan-keys-reversed | hylix | flat | 32 | +0 |
| baseline → optimized | scan-keys-empty | hylix | flat | 32 | +0 |
| baseline → optimized | scan-keys-bad-kind | hylix | flat | 32 | +0 |
| baseline → optimized | rows-all | hylix | flat | 32 | +0 |
| baseline → optimized | rows-all | hylix | flat | 1024 | +0 |
| baseline → optimized | rows-prefix | hylix | flat | 32 | +0 |
| baseline → optimized | rows-zero | hylix | flat | 32 | +0 |
| baseline → optimized | rows-filter | hylix | flat | 32 | +0 |
| baseline → optimized | rows-mapper-first | hylix | flat | 32 | +0 |
| baseline → optimized | rows-mapper-third | hylix | flat | 32 | +0 |
| baseline → optimized | rows-empty | hylix | flat | 32 | +0 |
| baseline → optimized | rows-bounded | hylix | flat | 32 | +0 |
| baseline → optimized | visit-all | hylix | flat | 32 | +0 |
| baseline → optimized | visit-all | hylix | flat | 1024 | +0 |
| baseline → optimized | visit-prefix | hylix | flat | 32 | +0 |
| baseline → optimized | visit-zero | hylix | flat | 32 | +0 |
| baseline → optimized | visit-filter | hylix | flat | 32 | +0 |
| baseline → optimized | visit-mapper-first | hylix | flat | 32 | +0 |
| baseline → optimized | visit-mapper-third | hylix | flat | 32 | +0 |
| baseline → optimized | visit-empty | hylix | flat | 32 | +0 |
| baseline → optimized | visit-bounded | hylix | flat | 32 | +0 |
| baseline → optimized | lookup-ordered | hylix | flat | 32 | +0 |
| baseline → optimized | lookup-prefix | hylix | flat | 32 | +0 |
| baseline → optimized | lookup-take | hylix | flat | 32 | +0 |
| baseline → optimized | lookup-zero | hylix | flat | 32 | +0 |
| baseline → optimized | lookup-filter | hylix | flat | 32 | +0 |
| baseline → optimized | lookup-error | hylix | flat | 32 | +0 |
| baseline → optimized | rows-hint-initial | hylix | flat | 32 | +0 |
| baseline → optimized | rows-hint-partial | hylix | flat | 32 | +0 |
| baseline → optimized | rows-hint-filter | hylix | flat | 32 | +0 |
| baseline → optimized | rows-hint-exhausted | hylix | flat | 32 | +0 |
| baseline → optimized | lookup-hint-initial | hylix | flat | 32 | +0 |
| baseline → optimized | lookup-hint-partial | hylix | flat | 32 | +0 |
| baseline → optimized | lookup-hint-filter | hylix | flat | 32 | +0 |
| baseline → optimized | lookup-hint-exhausted | hylix | flat | 32 | +0 |
| baseline → optimized | entries-hint-initial | hylix | flat | 32 | +0 |
| baseline → optimized | entries-hint-partial | hylix | flat | 32 | +0 |
| baseline → optimized | entries-hint-filter | hylix | flat | 32 | +0 |
| baseline → optimized | entries-hint-exhausted | hylix | flat | 32 | +0 |
| baseline → optimized | index-view | hylix | flat | 32 | +0 |
| baseline → optimized | query-view | hylix | flat | 32 | +0 |
| baseline → optimized | custom-query | hylix | flat | 32 | +0 |
| baseline → optimized | index-length | hylix | flat | 32 | +0 |
| baseline → optimized | index-length | hylix | flat | 1024 | +0 |
| baseline → optimized | index-length-zero | hylix | flat | 32 | +0 |
| baseline → optimized | index-empty | hylix | flat | 32 | +0 |
| baseline → optimized | index-empty | hylix | flat | 1024 | +0 |
| baseline → optimized | index-empty-zero | hylix | flat | 32 | +0 |
| baseline → optimized | index-first-hit | hylix | flat | 32 | +0 |
| baseline → optimized | index-first-miss | hylix | flat | 32 | +0 |
| baseline → optimized | index-first-name | hylix | flat | 32 | +0 |
| baseline → optimized | index-scan-score | hylix | flat | 32 | +0 |
| baseline → optimized | index-scan-score | hylix | flat | 1024 | +0 |
| baseline → optimized | index-scan-zero | hylix | flat | 32 | +0 |
| baseline → optimized | index-scan-country-after | hylix | flat | 32 | +0 |
| baseline → optimized | index-scan-text | hylix | flat | 32 | +0 |
| baseline → optimized | index-scan-bounds | hylix | flat | 32 | +0 |
| baseline → optimized | index-scan-empty | hylix | flat | 32 | +0 |
| baseline → optimized | entries-score | hylix | flat | 32 | +0 |
| baseline → optimized | entries-score | hylix | flat | 1024 | +0 |
| baseline → optimized | entries-zero | hylix | flat | 32 | +0 |
| baseline → optimized | entries-country-after | hylix | flat | 32 | +0 |
| baseline → optimized | entries-text | hylix | flat | 32 | +0 |
| baseline → optimized | entries-bounds | hylix | flat | 32 | +0 |
| baseline → optimized | entries-empty | hylix | flat | 32 | +0 |
| baseline → optimized | index-rows-score | hylix | flat | 32 | +0 |
| baseline → optimized | index-rows-score | hylix | flat | 1024 | +0 |
| baseline → optimized | index-rows-zero | hylix | flat | 32 | +0 |
| baseline → optimized | index-rows-country-after | hylix | flat | 32 | +0 |
| baseline → optimized | index-rows-text | hylix | flat | 32 | +0 |
| baseline → optimized | index-rows-bounds | hylix | flat | 32 | +0 |
| baseline → optimized | index-rows-empty | hylix | flat | 32 | +0 |
| baseline → optimized | descending-tie-order | hylix | flat | 32 | +0 |
| baseline → optimized | composite-range | hylix | flat | 32 | +0 |
| baseline → optimized | insert-table-0 | hylix | flat | 32 | +0 |
| baseline → optimized | insert-table-0 | hylix | flat | 1024 | +0 |
| baseline → optimized | insert-table-1 | hylix | flat | 32 | +0 |
| baseline → optimized | insert-table-2 | hylix | flat | 32 | +0 |
| baseline → optimized | insert-table-2 | hylix | flat | 1024 | +0 |
| baseline → optimized | insert-table-3 | hylix | flat | 32 | +0 |
| baseline → optimized | insert-table-4 | hylix | flat | 32 | +0 |
| baseline → optimized | insert-table-10 | hylix | flat | 32 | +0 |
| baseline → optimized | insert-table-11 | hylix | flat | 32 | +0 |
| baseline → optimized | insert-four-minimum | hylix | flat | 32 | +0 |
| baseline → optimized | insert-duplicate | hylix | flat | 32 | +0 |
| baseline → optimized | insert-invalid-age | hylix | flat | 32 | +0 |
| baseline → optimized | insert-long-name | hylix | flat | 32 | +0 |
| baseline → optimized | insert-unique | hylix | flat | 32 | +0 |
| baseline → optimized | insert-sparse-absent | hylix | flat | 32 | +0 |
| baseline → optimized | insert-missing-parent | hylix | flat | 32 | +0 |
| baseline → optimized | insert-bad-canonical-null | hylix | flat | 32 | +0 |
| baseline → optimized | insert-self-reference | hylix | flat | 32 | +0 |
| baseline → optimized | replace-same | hylix | flat | 32 | +0 |
| baseline → optimized | replace-score-only | hylix | flat | 32 | +0 |
| baseline → optimized | replace-score-only | hylix | flat | 1024 | +0 |
| baseline → optimized | replace-all-indexes | hylix | flat | 32 | +0 |
| baseline → optimized | replace-missing | hylix | flat | 32 | +0 |
| baseline → optimized | replace-invalid | hylix | flat | 32 | +0 |
| baseline → optimized | upsert-same | hylix | flat | 32 | +0 |
| baseline → optimized | upsert-score-only | hylix | flat | 32 | +0 |
| baseline → optimized | upsert-score-only | hylix | flat | 1024 | +0 |
| baseline → optimized | upsert-all-indexes | hylix | flat | 32 | +0 |
| baseline → optimized | upsert-missing | hylix | flat | 32 | +0 |
| baseline → optimized | upsert-invalid | hylix | flat | 32 | +0 |
| baseline → optimized | update-same | hylix | flat | 32 | +0 |
| baseline → optimized | update-score-only | hylix | flat | 32 | +0 |
| baseline → optimized | update-score-only | hylix | flat | 1024 | +0 |
| baseline → optimized | update-all-indexes | hylix | flat | 32 | +0 |
| baseline → optimized | update-missing | hylix | flat | 32 | +0 |
| baseline → optimized | update-invalid | hylix | flat | 32 | +0 |
| baseline → optimized | update-factory-refusal | hylix | flat | 32 | +0 |
| baseline → optimized | replace-unique-refusal | hylix | flat | 32 | +0 |
| baseline → optimized | replace-sparse-absence | hylix | flat | 32 | +0 |
| baseline → optimized | replace-sparse-presence | hylix | flat | 32 | +0 |
| baseline → optimized | insert-batch-0 | hylix | flat | 32 | +0 |
| baseline → optimized | insert-batch-1 | hylix | flat | 32 | +0 |
| baseline → optimized | insert-batch-16 | hylix | flat | 32 | +0 |
| baseline → optimized | insert-batch-100 | hylix | flat | 32 | +0 |
| baseline → optimized | insert-batch-failure-0 | hylix | flat | 32 | +0 |
| baseline → optimized | insert-batch-failure-7 | hylix | flat | 32 | +0 |
| baseline → optimized | insert-batch-failure-15 | hylix | flat | 32 | +0 |
| baseline → optimized | insert-batch-suffix | hylix | flat | 32 | +0 |
| baseline → optimized | replace-batch-0 | hylix | flat | 32 | +0 |
| baseline → optimized | replace-batch-1 | hylix | flat | 32 | +0 |
| baseline → optimized | replace-batch-16 | hylix | flat | 32 | +0 |
| baseline → optimized | replace-batch-100 | hylix | flat | 32 | +0 |
| baseline → optimized | replace-batch-failure-0 | hylix | flat | 32 | +0 |
| baseline → optimized | replace-batch-failure-7 | hylix | flat | 32 | +0 |
| baseline → optimized | replace-batch-failure-15 | hylix | flat | 32 | +0 |
| baseline → optimized | replace-batch-suffix | hylix | flat | 32 | +0 |
| baseline → optimized | upsert-batch-0 | hylix | flat | 32 | +0 |
| baseline → optimized | upsert-batch-1 | hylix | flat | 32 | +0 |
| baseline → optimized | upsert-batch-16 | hylix | flat | 32 | +0 |
| baseline → optimized | upsert-batch-100 | hylix | flat | 32 | +0 |
| baseline → optimized | upsert-batch-failure-0 | hylix | flat | 32 | +0 |
| baseline → optimized | upsert-batch-failure-7 | hylix | flat | 32 | +0 |
| baseline → optimized | upsert-batch-failure-15 | hylix | flat | 32 | +0 |
| baseline → optimized | upsert-batch-suffix | hylix | flat | 32 | +0 |
| baseline → optimized | atomic-success | hylix | flat | 32 | +0 |
| baseline → optimized | atomic-late-refusal | hylix | flat | 32 | +0 |
| baseline → optimized | atomic-explicit-trap | hylix | flat | 32 | +0 |
| baseline → optimized | atomic-factory-trap | hylix | flat | 32 | +0 |
| baseline → optimized | remove-existing | hylix | flat | 32 | +0 |
| baseline → optimized | remove-existing | hylix | flat | 1024 | +0 |
| baseline → optimized | remove-missing | hylix | flat | 32 | +0 |
| baseline → optimized | remove-effects-existing | hylix | flat | 32 | +0 |
| baseline → optimized | remove-effects-existing | hylix | flat | 1024 | +0 |
| baseline → optimized | remove-effects-missing | hylix | flat | 32 | +0 |
| baseline → optimized | remove-many-two | hylix | flat | 32 | +0 |
| baseline → optimized | remove-many-duplicates | hylix | flat | 32 | +0 |
| baseline → optimized | remove-many-missing | hylix | flat | 32 | +0 |
| baseline → optimized | clear-table | hylix | flat | 32 | +0 |
| baseline → optimized | clear-table | hylix | flat | 1024 | +0 |
| baseline → optimized | clear-table-empty | hylix | flat | 32 | +0 |
| baseline → optimized | clear-table-zero-rows | hylix | flat | 32 | +0 |
| baseline → optimized | clear-table-zero-edges | hylix | flat | 32 | +0 |
| baseline → optimized | clear-table-zero-bytes | hylix | flat | 32 | +0 |
| baseline → optimized | clear-table-bound-rows | hylix | flat | 32 | +0 |
| baseline → optimized | clear-table-bound-bytes | hylix | flat | 32 | +0 |
| baseline → optimized | clear-all | hylix | flat | 32 | +0 |
| baseline → optimized | clear-all | hylix | flat | 1024 | +0 |
| baseline → optimized | clear-all-empty | hylix | flat | 32 | +0 |
| baseline → optimized | clear-all-zero-rows | hylix | flat | 32 | +0 |
| baseline → optimized | clear-all-zero-bytes | hylix | flat | 32 | +0 |
| baseline → optimized | clear-all-bound-rows | hylix | flat | 32 | +0 |
| baseline → optimized | clear-all-bound-bytes | hylix | flat | 32 | +0 |
| baseline → optimized | relationship-cascade | hylix | flat | 32 | +0 |
| baseline → optimized | relationship-restrict | hylix | flat | 32 | +0 |
| baseline → optimized | relationship-null | hylix | flat | 32 | +0 |
| baseline → optimized | relationship-null-conflict | hylix | flat | 32 | +0 |
| baseline → optimized | relationship-null-grouped | hylix | flat | 32 | +0 |
| baseline → optimized | relationship-null-alias | hylix | flat | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-rows | hylix | flat | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-edges | hylix | flat | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-bytes | hylix | flat | 32 | +0 |
| baseline → optimized | relationship-cycle-diamond | hylix | flat | 32 | +0 |
| baseline → optimized | bind-full-world | hylix | flat | 32 | +0 |
| baseline → optimized | create-attach-bind | hylix | flat | 32 | +0 |
| baseline → optimized | planner-empty | hylix | flat | 32 | +0 |
| baseline → optimized | planner-cascade | hylix | flat | 32 | +0 |
| baseline → optimized | planner-restrict | hylix | flat | 32 | +0 |
| baseline → optimized | planner-null | hylix | flat | 32 | +0 |
| baseline → optimized | plan-accessors-empty | hylix | flat | 32 | +0 |
| baseline → optimized | plan-accessors-cascade | hylix | flat | 32 | +0 |
| baseline → optimized | plan-accessors-restrict | hylix | flat | 32 | +0 |
| baseline → optimized | plan-accessors-null | hylix | flat | 32 | +0 |
| baseline → optimized | text-empty | hylix | flat | 32 | +0 |
| baseline → optimized | text-valid | hylix | flat | 32 | +0 |
| baseline → optimized | text-utf8-full | hylix | flat | 32 | +0 |
| baseline → optimized | text-overlength | hylix | flat | 32 | +0 |
| baseline → optimized | key-codec | hylix | flat | 32 | +0 |
| baseline → optimized | owning-projected | hylix | flat | 32 | +0 |
| baseline → optimized | owning-body | hylix | flat | 32 | +0 |
| baseline → optimized | owning-contains | hylix | flat | 32 | +0 |
| baseline → optimized | owning-replace | hylix | flat | 32 | +0 |
| baseline → optimized | component-primary-empty | hylix | flat | 32 | +0 |
| baseline → optimized | component-primary | hylix | flat | 32 | +0 |
| baseline → optimized | component-primary | hylix | flat | 1024 | +0 |
| baseline → optimized | component-composed-five-empty | hylix | flat | 32 | +0 |
| baseline → optimized | component-composed-five | hylix | flat | 32 | +0 |
| baseline → optimized | component-composed-five | hylix | flat | 1024 | +0 |
| baseline → optimized | component-validation | hylix | flat | 32 | +0 |
| baseline → optimized | component-projections | hylix | flat | 32 | +0 |
| baseline → optimized | component-index-0-empty | hylix | flat | 32 | +0 |
| baseline → optimized | component-index-0 | hylix | flat | 32 | +0 |
| baseline → optimized | component-index-0 | hylix | flat | 1024 | +0 |
| baseline → optimized | component-index-1-empty | hylix | flat | 32 | +0 |
| baseline → optimized | component-index-1 | hylix | flat | 32 | +0 |
| baseline → optimized | component-index-1 | hylix | flat | 1024 | +0 |
| baseline → optimized | component-index-2-empty | hylix | flat | 32 | +0 |
| baseline → optimized | component-index-2 | hylix | flat | 32 | +0 |
| baseline → optimized | component-index-2 | hylix | flat | 1024 | +0 |
| baseline → optimized | component-index-3-empty | hylix | flat | 32 | +0 |
| baseline → optimized | component-index-3 | hylix | flat | 32 | +0 |
| baseline → optimized | component-index-3 | hylix | flat | 1024 | +0 |
| baseline → optimized | component-unique-map | hylix | flat | 32 | +0 |
| baseline → optimized | component-unique-set | hylix | flat | 32 | +0 |
| baseline → optimized | component-sorted-build | hylix | flat | 32 | +0 |
| baseline → optimized | migration-12 | hylix | flat | 32 | +0 |
| baseline → optimized | migration-20 | hylix | flat | 32 | +0 |
| baseline → optimized | migration-20 | hylix | flat | 1024 | +0 |
| baseline → optimized | migration-21 | hylix | flat | 32 | +0 |
| baseline → optimized | migration-21 | hylix | flat | 1024 | +0 |
| baseline → optimized | migration-22 | hylix | flat | 32 | +0 |
| baseline → optimized | migration-22 | hylix | flat | 1024 | +0 |
| baseline → optimized | migration-23 | hylix | flat | 32 | +0 |
| baseline → optimized | migration-24 | hylix | flat | 32 | +0 |
| baseline → optimized | migration-24 | hylix | flat | 1024 | +0 |
| baseline → optimized | migration-26 | hylix | flat | 32 | +0 |
| baseline → optimized | migration-bad-final-parent | hylix | flat | 32 | +0 |
| baseline → optimized | migration-bad-final-parent | hylix | flat | 1024 | +0 |
| baseline → optimized | migration-late-trap | hylix | flat | 32 | +0 |
| baseline → optimized | migration-late-trap | hylix | flat | 1024 | +0 |
| baseline → optimized | migration-mapper-refusal | hylix | flat | 32 | +0 |
| baseline → optimized | migration-mapper-refusal | hylix | flat | 1024 | +0 |
| baseline → optimized | remove-missing-tiny-byte-budget | hylix | flat | 32 | +0 |
| baseline → optimized | remove-present-tiny-byte-budget | hylix | flat | 32 | +0 |
| baseline → optimized | remove-effects-missing-tiny-byte-budget | hylix | flat | 32 | +0 |
| baseline → optimized | remove-effects-present-tiny-byte-budget | hylix | flat | 32 | +0 |
| baseline → optimized | frame-hit | minima | reference | 32 | +0 |
| baseline → optimized | frame-hit | minima | reference | 1024 | +0 |
| baseline → optimized | read-empty-hit | minima | reference | 32 | +0 |
| baseline → optimized | read-empty-hit | minima | reference | 1024 | +0 |
| baseline → optimized | db-with-row-hit | minima | reference | 32 | +0 |
| baseline → optimized | db-with-row-hit | minima | reference | 1024 | +0 |
| baseline → optimized | db-with-row-miss | minima | reference | 32 | +0 |
| baseline → optimized | table-with-row-hit | minima | reference | 32 | +0 |
| baseline → optimized | table-with-row-hit | minima | reference | 1024 | +0 |
| baseline → optimized | table-with-row-miss | minima | reference | 32 | +0 |
| baseline → optimized | db-contains-hit | minima | reference | 32 | +0 |
| baseline → optimized | db-contains-hit | minima | reference | 1024 | +0 |
| baseline → optimized | db-contains-miss | minima | reference | 32 | +0 |
| baseline → optimized | table-contains-hit | minima | reference | 32 | +0 |
| baseline → optimized | table-contains-hit | minima | reference | 1024 | +0 |
| baseline → optimized | table-contains-miss | minima | reference | 32 | +0 |
| baseline → optimized | length-nonempty | minima | reference | 32 | +0 |
| baseline → optimized | length-nonempty | minima | reference | 1024 | +0 |
| baseline → optimized | length-zero | minima | reference | 32 | +0 |
| baseline → optimized | empty-nonempty | minima | reference | 32 | +0 |
| baseline → optimized | empty-nonempty | minima | reference | 1024 | +0 |
| baseline → optimized | empty-zero | minima | reference | 32 | +0 |
| baseline → optimized | scan-keys-all | minima | reference | 32 | +0 |
| baseline → optimized | scan-keys-all | minima | reference | 1024 | +0 |
| baseline → optimized | scan-keys-zero | minima | reference | 32 | +0 |
| baseline → optimized | scan-keys-bounded | minima | reference | 32 | +0 |
| baseline → optimized | scan-keys-after | minima | reference | 32 | +0 |
| baseline → optimized | scan-keys-reversed | minima | reference | 32 | +0 |
| baseline → optimized | scan-keys-empty | minima | reference | 32 | +0 |
| baseline → optimized | scan-keys-bad-kind | minima | reference | 32 | +0 |
| baseline → optimized | rows-all | minima | reference | 32 | +0 |
| baseline → optimized | rows-all | minima | reference | 1024 | +0 |
| baseline → optimized | rows-prefix | minima | reference | 32 | +0 |
| baseline → optimized | rows-zero | minima | reference | 32 | +0 |
| baseline → optimized | rows-filter | minima | reference | 32 | +0 |
| baseline → optimized | rows-mapper-first | minima | reference | 32 | +0 |
| baseline → optimized | rows-mapper-third | minima | reference | 32 | +0 |
| baseline → optimized | rows-empty | minima | reference | 32 | +0 |
| baseline → optimized | rows-bounded | minima | reference | 32 | +0 |
| baseline → optimized | visit-all | minima | reference | 32 | +0 |
| baseline → optimized | visit-all | minima | reference | 1024 | +0 |
| baseline → optimized | visit-prefix | minima | reference | 32 | +0 |
| baseline → optimized | visit-zero | minima | reference | 32 | +0 |
| baseline → optimized | visit-filter | minima | reference | 32 | +0 |
| baseline → optimized | visit-mapper-first | minima | reference | 32 | +0 |
| baseline → optimized | visit-mapper-third | minima | reference | 32 | +0 |
| baseline → optimized | visit-empty | minima | reference | 32 | +0 |
| baseline → optimized | visit-bounded | minima | reference | 32 | +0 |
| baseline → optimized | lookup-ordered | minima | reference | 32 | +0 |
| baseline → optimized | lookup-prefix | minima | reference | 32 | +0 |
| baseline → optimized | lookup-take | minima | reference | 32 | +0 |
| baseline → optimized | lookup-zero | minima | reference | 32 | +0 |
| baseline → optimized | lookup-filter | minima | reference | 32 | +0 |
| baseline → optimized | lookup-error | minima | reference | 32 | +0 |
| baseline → optimized | rows-hint-initial | minima | reference | 32 | +0 |
| baseline → optimized | rows-hint-partial | minima | reference | 32 | +0 |
| baseline → optimized | rows-hint-filter | minima | reference | 32 | +0 |
| baseline → optimized | rows-hint-exhausted | minima | reference | 32 | +0 |
| baseline → optimized | lookup-hint-initial | minima | reference | 32 | +0 |
| baseline → optimized | lookup-hint-partial | minima | reference | 32 | +0 |
| baseline → optimized | lookup-hint-filter | minima | reference | 32 | +0 |
| baseline → optimized | lookup-hint-exhausted | minima | reference | 32 | +0 |
| baseline → optimized | entries-hint-initial | minima | reference | 32 | +0 |
| baseline → optimized | entries-hint-partial | minima | reference | 32 | +0 |
| baseline → optimized | entries-hint-filter | minima | reference | 32 | +0 |
| baseline → optimized | entries-hint-exhausted | minima | reference | 32 | +0 |
| baseline → optimized | index-view | minima | reference | 32 | +0 |
| baseline → optimized | query-view | minima | reference | 32 | +0 |
| baseline → optimized | custom-query | minima | reference | 32 | +0 |
| baseline → optimized | index-length | minima | reference | 32 | +0 |
| baseline → optimized | index-length | minima | reference | 1024 | +0 |
| baseline → optimized | index-length-zero | minima | reference | 32 | +0 |
| baseline → optimized | index-empty | minima | reference | 32 | +0 |
| baseline → optimized | index-empty | minima | reference | 1024 | +0 |
| baseline → optimized | index-empty-zero | minima | reference | 32 | +0 |
| baseline → optimized | index-first-hit | minima | reference | 32 | +0 |
| baseline → optimized | index-first-miss | minima | reference | 32 | +0 |
| baseline → optimized | index-first-name | minima | reference | 32 | +0 |
| baseline → optimized | index-scan-score | minima | reference | 32 | +0 |
| baseline → optimized | index-scan-score | minima | reference | 1024 | +0 |
| baseline → optimized | index-scan-zero | minima | reference | 32 | +0 |
| baseline → optimized | index-scan-country-after | minima | reference | 32 | +0 |
| baseline → optimized | index-scan-text | minima | reference | 32 | +0 |
| baseline → optimized | index-scan-bounds | minima | reference | 32 | +0 |
| baseline → optimized | index-scan-empty | minima | reference | 32 | +0 |
| baseline → optimized | entries-score | minima | reference | 32 | +0 |
| baseline → optimized | entries-score | minima | reference | 1024 | +0 |
| baseline → optimized | entries-zero | minima | reference | 32 | +0 |
| baseline → optimized | entries-country-after | minima | reference | 32 | +0 |
| baseline → optimized | entries-text | minima | reference | 32 | +0 |
| baseline → optimized | entries-bounds | minima | reference | 32 | +0 |
| baseline → optimized | entries-empty | minima | reference | 32 | +0 |
| baseline → optimized | index-rows-score | minima | reference | 32 | +0 |
| baseline → optimized | index-rows-score | minima | reference | 1024 | +0 |
| baseline → optimized | index-rows-zero | minima | reference | 32 | +0 |
| baseline → optimized | index-rows-country-after | minima | reference | 32 | +0 |
| baseline → optimized | index-rows-text | minima | reference | 32 | +0 |
| baseline → optimized | index-rows-bounds | minima | reference | 32 | +0 |
| baseline → optimized | index-rows-empty | minima | reference | 32 | +0 |
| baseline → optimized | descending-tie-order | minima | reference | 32 | +0 |
| baseline → optimized | composite-range | minima | reference | 32 | +0 |
| baseline → optimized | insert-table-0 | minima | reference | 32 | +0 |
| baseline → optimized | insert-table-0 | minima | reference | 1024 | +0 |
| baseline → optimized | insert-table-1 | minima | reference | 32 | +0 |
| baseline → optimized | insert-table-2 | minima | reference | 32 | +0 |
| baseline → optimized | insert-table-2 | minima | reference | 1024 | +0 |
| baseline → optimized | insert-table-3 | minima | reference | 32 | +0 |
| baseline → optimized | insert-table-4 | minima | reference | 32 | +0 |
| baseline → optimized | insert-table-10 | minima | reference | 32 | +0 |
| baseline → optimized | insert-table-11 | minima | reference | 32 | +0 |
| baseline → optimized | insert-four-minimum | minima | reference | 32 | +0 |
| baseline → optimized | insert-duplicate | minima | reference | 32 | +0 |
| baseline → optimized | insert-invalid-age | minima | reference | 32 | +0 |
| baseline → optimized | insert-long-name | minima | reference | 32 | +0 |
| baseline → optimized | insert-unique | minima | reference | 32 | +0 |
| baseline → optimized | insert-sparse-absent | minima | reference | 32 | +0 |
| baseline → optimized | insert-missing-parent | minima | reference | 32 | +0 |
| baseline → optimized | insert-bad-canonical-null | minima | reference | 32 | +0 |
| baseline → optimized | insert-self-reference | minima | reference | 32 | +0 |
| baseline → optimized | replace-same | minima | reference | 32 | +0 |
| baseline → optimized | replace-score-only | minima | reference | 32 | +0 |
| baseline → optimized | replace-score-only | minima | reference | 1024 | +0 |
| baseline → optimized | replace-all-indexes | minima | reference | 32 | +0 |
| baseline → optimized | replace-missing | minima | reference | 32 | +0 |
| baseline → optimized | replace-invalid | minima | reference | 32 | +0 |
| baseline → optimized | upsert-same | minima | reference | 32 | +0 |
| baseline → optimized | upsert-score-only | minima | reference | 32 | +0 |
| baseline → optimized | upsert-score-only | minima | reference | 1024 | +0 |
| baseline → optimized | upsert-all-indexes | minima | reference | 32 | +0 |
| baseline → optimized | upsert-missing | minima | reference | 32 | +0 |
| baseline → optimized | upsert-invalid | minima | reference | 32 | +0 |
| baseline → optimized | update-same | minima | reference | 32 | +0 |
| baseline → optimized | update-score-only | minima | reference | 32 | +0 |
| baseline → optimized | update-score-only | minima | reference | 1024 | +0 |
| baseline → optimized | update-all-indexes | minima | reference | 32 | +0 |
| baseline → optimized | update-missing | minima | reference | 32 | +0 |
| baseline → optimized | update-invalid | minima | reference | 32 | +0 |
| baseline → optimized | update-factory-refusal | minima | reference | 32 | +0 |
| baseline → optimized | replace-unique-refusal | minima | reference | 32 | +0 |
| baseline → optimized | replace-sparse-absence | minima | reference | 32 | +0 |
| baseline → optimized | replace-sparse-presence | minima | reference | 32 | +0 |
| baseline → optimized | insert-batch-0 | minima | reference | 32 | +0 |
| baseline → optimized | insert-batch-1 | minima | reference | 32 | +0 |
| baseline → optimized | insert-batch-16 | minima | reference | 32 | +0 |
| baseline → optimized | insert-batch-100 | minima | reference | 32 | +0 |
| baseline → optimized | insert-batch-failure-0 | minima | reference | 32 | +0 |
| baseline → optimized | insert-batch-failure-7 | minima | reference | 32 | +0 |
| baseline → optimized | insert-batch-failure-15 | minima | reference | 32 | +0 |
| baseline → optimized | insert-batch-suffix | minima | reference | 32 | +0 |
| baseline → optimized | replace-batch-0 | minima | reference | 32 | +0 |
| baseline → optimized | replace-batch-1 | minima | reference | 32 | +0 |
| baseline → optimized | replace-batch-16 | minima | reference | 32 | +0 |
| baseline → optimized | replace-batch-100 | minima | reference | 32 | +0 |
| baseline → optimized | replace-batch-failure-0 | minima | reference | 32 | +0 |
| baseline → optimized | replace-batch-failure-7 | minima | reference | 32 | +0 |
| baseline → optimized | replace-batch-failure-15 | minima | reference | 32 | +0 |
| baseline → optimized | replace-batch-suffix | minima | reference | 32 | +0 |
| baseline → optimized | upsert-batch-0 | minima | reference | 32 | +0 |
| baseline → optimized | upsert-batch-1 | minima | reference | 32 | +0 |
| baseline → optimized | upsert-batch-16 | minima | reference | 32 | +0 |
| baseline → optimized | upsert-batch-100 | minima | reference | 32 | +0 |
| baseline → optimized | upsert-batch-failure-0 | minima | reference | 32 | +0 |
| baseline → optimized | upsert-batch-failure-7 | minima | reference | 32 | +0 |
| baseline → optimized | upsert-batch-failure-15 | minima | reference | 32 | +0 |
| baseline → optimized | upsert-batch-suffix | minima | reference | 32 | +0 |
| baseline → optimized | atomic-success | minima | reference | 32 | +0 |
| baseline → optimized | atomic-late-refusal | minima | reference | 32 | +0 |
| baseline → optimized | atomic-explicit-trap | minima | reference | 32 | +0 |
| baseline → optimized | atomic-factory-trap | minima | reference | 32 | +0 |
| baseline → optimized | remove-existing | minima | reference | 32 | +0 |
| baseline → optimized | remove-existing | minima | reference | 1024 | +0 |
| baseline → optimized | remove-missing | minima | reference | 32 | +0 |
| baseline → optimized | remove-effects-existing | minima | reference | 32 | +0 |
| baseline → optimized | remove-effects-existing | minima | reference | 1024 | +0 |
| baseline → optimized | remove-effects-missing | minima | reference | 32 | +0 |
| baseline → optimized | remove-many-two | minima | reference | 32 | +0 |
| baseline → optimized | remove-many-duplicates | minima | reference | 32 | +0 |
| baseline → optimized | remove-many-missing | minima | reference | 32 | +0 |
| baseline → optimized | clear-table | minima | reference | 32 | +0 |
| baseline → optimized | clear-table | minima | reference | 1024 | +0 |
| baseline → optimized | clear-table-empty | minima | reference | 32 | +0 |
| baseline → optimized | clear-table-zero-rows | minima | reference | 32 | +0 |
| baseline → optimized | clear-table-zero-edges | minima | reference | 32 | +0 |
| baseline → optimized | clear-table-zero-bytes | minima | reference | 32 | +0 |
| baseline → optimized | clear-table-bound-rows | minima | reference | 32 | +0 |
| baseline → optimized | clear-table-bound-bytes | minima | reference | 32 | +0 |
| baseline → optimized | clear-all | minima | reference | 32 | +0 |
| baseline → optimized | clear-all | minima | reference | 1024 | +0 |
| baseline → optimized | clear-all-empty | minima | reference | 32 | +0 |
| baseline → optimized | clear-all-zero-rows | minima | reference | 32 | +0 |
| baseline → optimized | clear-all-zero-bytes | minima | reference | 32 | +0 |
| baseline → optimized | clear-all-bound-rows | minima | reference | 32 | +0 |
| baseline → optimized | clear-all-bound-bytes | minima | reference | 32 | +0 |
| baseline → optimized | relationship-cascade | minima | reference | 32 | +0 |
| baseline → optimized | relationship-restrict | minima | reference | 32 | +0 |
| baseline → optimized | relationship-null | minima | reference | 32 | +0 |
| baseline → optimized | relationship-null-conflict | minima | reference | 32 | +0 |
| baseline → optimized | relationship-null-grouped | minima | reference | 32 | +0 |
| baseline → optimized | relationship-null-alias | minima | reference | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-rows | minima | reference | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-edges | minima | reference | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-bytes | minima | reference | 32 | +0 |
| baseline → optimized | relationship-cycle-diamond | minima | reference | 32 | +0 |
| baseline → optimized | bind-full-world | minima | reference | 32 | +0 |
| baseline → optimized | create-attach-bind | minima | reference | 32 | +0 |
| baseline → optimized | minima-root | minima | reference | 32 | +0 |
| baseline → optimized | minima-resource-construction | minima | reference | 32 | +0 |
| baseline → optimized | planner-empty | minima | reference | 32 | +0 |
| baseline → optimized | planner-cascade | minima | reference | 32 | +0 |
| baseline → optimized | planner-restrict | minima | reference | 32 | +0 |
| baseline → optimized | planner-null | minima | reference | 32 | +0 |
| baseline → optimized | plan-accessors-empty | minima | reference | 32 | +0 |
| baseline → optimized | plan-accessors-cascade | minima | reference | 32 | +0 |
| baseline → optimized | plan-accessors-restrict | minima | reference | 32 | +0 |
| baseline → optimized | plan-accessors-null | minima | reference | 32 | +0 |
| baseline → optimized | text-empty | minima | reference | 32 | +0 |
| baseline → optimized | text-valid | minima | reference | 32 | +0 |
| baseline → optimized | text-utf8-full | minima | reference | 32 | +0 |
| baseline → optimized | text-overlength | minima | reference | 32 | +0 |
| baseline → optimized | key-codec | minima | reference | 32 | +0 |
| baseline → optimized | component-primary-empty | minima | reference | 32 | +0 |
| baseline → optimized | component-primary | minima | reference | 32 | +0 |
| baseline → optimized | component-primary | minima | reference | 1024 | +0 |
| baseline → optimized | component-composed-five-empty | minima | reference | 32 | +0 |
| baseline → optimized | component-composed-five | minima | reference | 32 | +0 |
| baseline → optimized | component-composed-five | minima | reference | 1024 | +0 |
| baseline → optimized | component-validation | minima | reference | 32 | +0 |
| baseline → optimized | component-projections | minima | reference | 32 | +0 |
| baseline → optimized | component-index-0-empty | minima | reference | 32 | +0 |
| baseline → optimized | component-index-0 | minima | reference | 32 | +0 |
| baseline → optimized | component-index-0 | minima | reference | 1024 | +0 |
| baseline → optimized | component-index-1-empty | minima | reference | 32 | +0 |
| baseline → optimized | component-index-1 | minima | reference | 32 | +0 |
| baseline → optimized | component-index-1 | minima | reference | 1024 | +0 |
| baseline → optimized | component-index-2-empty | minima | reference | 32 | +0 |
| baseline → optimized | component-index-2 | minima | reference | 32 | +0 |
| baseline → optimized | component-index-2 | minima | reference | 1024 | +0 |
| baseline → optimized | component-index-3-empty | minima | reference | 32 | +0 |
| baseline → optimized | component-index-3 | minima | reference | 32 | +0 |
| baseline → optimized | component-index-3 | minima | reference | 1024 | +0 |
| baseline → optimized | component-unique-map | minima | reference | 32 | +0 |
| baseline → optimized | component-unique-set | minima | reference | 32 | +0 |
| baseline → optimized | component-sorted-build | minima | reference | 32 | +0 |
| baseline → optimized | component-grouped-read | minima | reference | 32 | +0 |
| baseline → optimized | migration-20 | minima | reference | 32 | +0 |
| baseline → optimized | migration-20 | minima | reference | 1024 | +0 |
| baseline → optimized | migration-21 | minima | reference | 32 | +0 |
| baseline → optimized | migration-21 | minima | reference | 1024 | +0 |
| baseline → optimized | migration-22 | minima | reference | 32 | +0 |
| baseline → optimized | migration-22 | minima | reference | 1024 | +0 |
| baseline → optimized | migration-23 | minima | reference | 32 | +0 |
| baseline → optimized | migration-24 | minima | reference | 32 | +0 |
| baseline → optimized | migration-24 | minima | reference | 1024 | +0 |
| baseline → optimized | migration-26 | minima | reference | 32 | +0 |
| baseline → optimized | migration-bad-final-parent | minima | reference | 32 | +0 |
| baseline → optimized | migration-bad-final-parent | minima | reference | 1024 | +0 |
| baseline → optimized | migration-late-trap | minima | reference | 32 | +0 |
| baseline → optimized | migration-late-trap | minima | reference | 1024 | +0 |
| baseline → optimized | migration-mapper-refusal | minima | reference | 32 | +0 |
| baseline → optimized | migration-mapper-refusal | minima | reference | 1024 | +0 |
| baseline → optimized | remove-missing-tiny-byte-budget | minima | reference | 32 | +0 |
| baseline → optimized | remove-present-tiny-byte-budget | minima | reference | 32 | +0 |
| baseline → optimized | remove-effects-missing-tiny-byte-budget | minima | reference | 32 | +0 |
| baseline → optimized | remove-effects-present-tiny-byte-budget | minima | reference | 32 | +0 |
| baseline → optimized | frame-hit | minima | flat | 32 | +0 |
| baseline → optimized | frame-hit | minima | flat | 1024 | +0 |
| baseline → optimized | read-empty-hit | minima | flat | 32 | +0 |
| baseline → optimized | read-empty-hit | minima | flat | 1024 | +0 |
| baseline → optimized | db-with-row-hit | minima | flat | 32 | +0 |
| baseline → optimized | db-with-row-hit | minima | flat | 1024 | +0 |
| baseline → optimized | db-with-row-miss | minima | flat | 32 | +0 |
| baseline → optimized | table-with-row-hit | minima | flat | 32 | +0 |
| baseline → optimized | table-with-row-hit | minima | flat | 1024 | +0 |
| baseline → optimized | table-with-row-miss | minima | flat | 32 | +0 |
| baseline → optimized | db-contains-hit | minima | flat | 32 | +0 |
| baseline → optimized | db-contains-hit | minima | flat | 1024 | +0 |
| baseline → optimized | db-contains-miss | minima | flat | 32 | +0 |
| baseline → optimized | table-contains-hit | minima | flat | 32 | +0 |
| baseline → optimized | table-contains-hit | minima | flat | 1024 | +0 |
| baseline → optimized | table-contains-miss | minima | flat | 32 | +0 |
| baseline → optimized | length-nonempty | minima | flat | 32 | +0 |
| baseline → optimized | length-nonempty | minima | flat | 1024 | +0 |
| baseline → optimized | length-zero | minima | flat | 32 | +0 |
| baseline → optimized | empty-nonempty | minima | flat | 32 | +0 |
| baseline → optimized | empty-nonempty | minima | flat | 1024 | +0 |
| baseline → optimized | empty-zero | minima | flat | 32 | +0 |
| baseline → optimized | scan-keys-all | minima | flat | 32 | +0 |
| baseline → optimized | scan-keys-all | minima | flat | 1024 | +0 |
| baseline → optimized | scan-keys-zero | minima | flat | 32 | +0 |
| baseline → optimized | scan-keys-bounded | minima | flat | 32 | +0 |
| baseline → optimized | scan-keys-after | minima | flat | 32 | +0 |
| baseline → optimized | scan-keys-reversed | minima | flat | 32 | +0 |
| baseline → optimized | scan-keys-empty | minima | flat | 32 | +0 |
| baseline → optimized | scan-keys-bad-kind | minima | flat | 32 | +0 |
| baseline → optimized | rows-all | minima | flat | 32 | +0 |
| baseline → optimized | rows-all | minima | flat | 1024 | +0 |
| baseline → optimized | rows-prefix | minima | flat | 32 | +0 |
| baseline → optimized | rows-zero | minima | flat | 32 | +0 |
| baseline → optimized | rows-filter | minima | flat | 32 | +0 |
| baseline → optimized | rows-mapper-first | minima | flat | 32 | +0 |
| baseline → optimized | rows-mapper-third | minima | flat | 32 | +0 |
| baseline → optimized | rows-empty | minima | flat | 32 | +0 |
| baseline → optimized | rows-bounded | minima | flat | 32 | +0 |
| baseline → optimized | visit-all | minima | flat | 32 | +0 |
| baseline → optimized | visit-all | minima | flat | 1024 | +0 |
| baseline → optimized | visit-prefix | minima | flat | 32 | +0 |
| baseline → optimized | visit-zero | minima | flat | 32 | +0 |
| baseline → optimized | visit-filter | minima | flat | 32 | +0 |
| baseline → optimized | visit-mapper-first | minima | flat | 32 | +0 |
| baseline → optimized | visit-mapper-third | minima | flat | 32 | +0 |
| baseline → optimized | visit-empty | minima | flat | 32 | +0 |
| baseline → optimized | visit-bounded | minima | flat | 32 | +0 |
| baseline → optimized | lookup-ordered | minima | flat | 32 | +0 |
| baseline → optimized | lookup-prefix | minima | flat | 32 | +0 |
| baseline → optimized | lookup-take | minima | flat | 32 | +0 |
| baseline → optimized | lookup-zero | minima | flat | 32 | +0 |
| baseline → optimized | lookup-filter | minima | flat | 32 | +0 |
| baseline → optimized | lookup-error | minima | flat | 32 | +0 |
| baseline → optimized | rows-hint-initial | minima | flat | 32 | +0 |
| baseline → optimized | rows-hint-partial | minima | flat | 32 | +0 |
| baseline → optimized | rows-hint-filter | minima | flat | 32 | +0 |
| baseline → optimized | rows-hint-exhausted | minima | flat | 32 | +0 |
| baseline → optimized | lookup-hint-initial | minima | flat | 32 | +0 |
| baseline → optimized | lookup-hint-partial | minima | flat | 32 | +0 |
| baseline → optimized | lookup-hint-filter | minima | flat | 32 | +0 |
| baseline → optimized | lookup-hint-exhausted | minima | flat | 32 | +0 |
| baseline → optimized | entries-hint-initial | minima | flat | 32 | +0 |
| baseline → optimized | entries-hint-partial | minima | flat | 32 | +0 |
| baseline → optimized | entries-hint-filter | minima | flat | 32 | +0 |
| baseline → optimized | entries-hint-exhausted | minima | flat | 32 | +0 |
| baseline → optimized | index-view | minima | flat | 32 | +0 |
| baseline → optimized | query-view | minima | flat | 32 | +0 |
| baseline → optimized | custom-query | minima | flat | 32 | +0 |
| baseline → optimized | index-length | minima | flat | 32 | +0 |
| baseline → optimized | index-length | minima | flat | 1024 | +0 |
| baseline → optimized | index-length-zero | minima | flat | 32 | +0 |
| baseline → optimized | index-empty | minima | flat | 32 | +0 |
| baseline → optimized | index-empty | minima | flat | 1024 | +0 |
| baseline → optimized | index-empty-zero | minima | flat | 32 | +0 |
| baseline → optimized | index-first-hit | minima | flat | 32 | +0 |
| baseline → optimized | index-first-miss | minima | flat | 32 | +0 |
| baseline → optimized | index-first-name | minima | flat | 32 | +0 |
| baseline → optimized | index-scan-score | minima | flat | 32 | +0 |
| baseline → optimized | index-scan-score | minima | flat | 1024 | +0 |
| baseline → optimized | index-scan-zero | minima | flat | 32 | +0 |
| baseline → optimized | index-scan-country-after | minima | flat | 32 | +0 |
| baseline → optimized | index-scan-text | minima | flat | 32 | +0 |
| baseline → optimized | index-scan-bounds | minima | flat | 32 | +0 |
| baseline → optimized | index-scan-empty | minima | flat | 32 | +0 |
| baseline → optimized | entries-score | minima | flat | 32 | +0 |
| baseline → optimized | entries-score | minima | flat | 1024 | +0 |
| baseline → optimized | entries-zero | minima | flat | 32 | +0 |
| baseline → optimized | entries-country-after | minima | flat | 32 | +0 |
| baseline → optimized | entries-text | minima | flat | 32 | +0 |
| baseline → optimized | entries-bounds | minima | flat | 32 | +0 |
| baseline → optimized | entries-empty | minima | flat | 32 | +0 |
| baseline → optimized | index-rows-score | minima | flat | 32 | +0 |
| baseline → optimized | index-rows-score | minima | flat | 1024 | +0 |
| baseline → optimized | index-rows-zero | minima | flat | 32 | +0 |
| baseline → optimized | index-rows-country-after | minima | flat | 32 | +0 |
| baseline → optimized | index-rows-text | minima | flat | 32 | +0 |
| baseline → optimized | index-rows-bounds | minima | flat | 32 | +0 |
| baseline → optimized | index-rows-empty | minima | flat | 32 | +0 |
| baseline → optimized | descending-tie-order | minima | flat | 32 | +0 |
| baseline → optimized | composite-range | minima | flat | 32 | +0 |
| baseline → optimized | insert-table-0 | minima | flat | 32 | +0 |
| baseline → optimized | insert-table-0 | minima | flat | 1024 | +0 |
| baseline → optimized | insert-table-1 | minima | flat | 32 | +0 |
| baseline → optimized | insert-table-2 | minima | flat | 32 | +0 |
| baseline → optimized | insert-table-2 | minima | flat | 1024 | +0 |
| baseline → optimized | insert-table-3 | minima | flat | 32 | +0 |
| baseline → optimized | insert-table-4 | minima | flat | 32 | +0 |
| baseline → optimized | insert-table-10 | minima | flat | 32 | +0 |
| baseline → optimized | insert-table-11 | minima | flat | 32 | +0 |
| baseline → optimized | insert-four-minimum | minima | flat | 32 | +0 |
| baseline → optimized | insert-duplicate | minima | flat | 32 | +0 |
| baseline → optimized | insert-invalid-age | minima | flat | 32 | +0 |
| baseline → optimized | insert-long-name | minima | flat | 32 | +0 |
| baseline → optimized | insert-unique | minima | flat | 32 | +0 |
| baseline → optimized | insert-sparse-absent | minima | flat | 32 | +0 |
| baseline → optimized | insert-missing-parent | minima | flat | 32 | +0 |
| baseline → optimized | insert-bad-canonical-null | minima | flat | 32 | +0 |
| baseline → optimized | insert-self-reference | minima | flat | 32 | +0 |
| baseline → optimized | replace-same | minima | flat | 32 | +0 |
| baseline → optimized | replace-score-only | minima | flat | 32 | +0 |
| baseline → optimized | replace-score-only | minima | flat | 1024 | +0 |
| baseline → optimized | replace-all-indexes | minima | flat | 32 | +0 |
| baseline → optimized | replace-missing | minima | flat | 32 | +0 |
| baseline → optimized | replace-invalid | minima | flat | 32 | +0 |
| baseline → optimized | upsert-same | minima | flat | 32 | +0 |
| baseline → optimized | upsert-score-only | minima | flat | 32 | +0 |
| baseline → optimized | upsert-score-only | minima | flat | 1024 | +0 |
| baseline → optimized | upsert-all-indexes | minima | flat | 32 | +0 |
| baseline → optimized | upsert-missing | minima | flat | 32 | +0 |
| baseline → optimized | upsert-invalid | minima | flat | 32 | +0 |
| baseline → optimized | update-same | minima | flat | 32 | +0 |
| baseline → optimized | update-score-only | minima | flat | 32 | +0 |
| baseline → optimized | update-score-only | minima | flat | 1024 | +0 |
| baseline → optimized | update-all-indexes | minima | flat | 32 | +0 |
| baseline → optimized | update-missing | minima | flat | 32 | +0 |
| baseline → optimized | update-invalid | minima | flat | 32 | +0 |
| baseline → optimized | update-factory-refusal | minima | flat | 32 | +0 |
| baseline → optimized | replace-unique-refusal | minima | flat | 32 | +0 |
| baseline → optimized | replace-sparse-absence | minima | flat | 32 | +0 |
| baseline → optimized | replace-sparse-presence | minima | flat | 32 | +0 |
| baseline → optimized | insert-batch-0 | minima | flat | 32 | +0 |
| baseline → optimized | insert-batch-1 | minima | flat | 32 | +0 |
| baseline → optimized | insert-batch-16 | minima | flat | 32 | +0 |
| baseline → optimized | insert-batch-100 | minima | flat | 32 | +0 |
| baseline → optimized | insert-batch-failure-0 | minima | flat | 32 | +0 |
| baseline → optimized | insert-batch-failure-7 | minima | flat | 32 | +0 |
| baseline → optimized | insert-batch-failure-15 | minima | flat | 32 | +0 |
| baseline → optimized | insert-batch-suffix | minima | flat | 32 | +0 |
| baseline → optimized | replace-batch-0 | minima | flat | 32 | +0 |
| baseline → optimized | replace-batch-1 | minima | flat | 32 | +0 |
| baseline → optimized | replace-batch-16 | minima | flat | 32 | +0 |
| baseline → optimized | replace-batch-100 | minima | flat | 32 | +0 |
| baseline → optimized | replace-batch-failure-0 | minima | flat | 32 | +0 |
| baseline → optimized | replace-batch-failure-7 | minima | flat | 32 | +0 |
| baseline → optimized | replace-batch-failure-15 | minima | flat | 32 | +0 |
| baseline → optimized | replace-batch-suffix | minima | flat | 32 | +0 |
| baseline → optimized | upsert-batch-0 | minima | flat | 32 | +0 |
| baseline → optimized | upsert-batch-1 | minima | flat | 32 | +0 |
| baseline → optimized | upsert-batch-16 | minima | flat | 32 | +0 |
| baseline → optimized | upsert-batch-100 | minima | flat | 32 | +0 |
| baseline → optimized | upsert-batch-failure-0 | minima | flat | 32 | +0 |
| baseline → optimized | upsert-batch-failure-7 | minima | flat | 32 | +0 |
| baseline → optimized | upsert-batch-failure-15 | minima | flat | 32 | +0 |
| baseline → optimized | upsert-batch-suffix | minima | flat | 32 | +0 |
| baseline → optimized | atomic-success | minima | flat | 32 | +0 |
| baseline → optimized | atomic-late-refusal | minima | flat | 32 | +0 |
| baseline → optimized | atomic-explicit-trap | minima | flat | 32 | +0 |
| baseline → optimized | atomic-factory-trap | minima | flat | 32 | +0 |
| baseline → optimized | remove-existing | minima | flat | 32 | +0 |
| baseline → optimized | remove-existing | minima | flat | 1024 | +0 |
| baseline → optimized | remove-missing | minima | flat | 32 | +0 |
| baseline → optimized | remove-effects-existing | minima | flat | 32 | +0 |
| baseline → optimized | remove-effects-existing | minima | flat | 1024 | +0 |
| baseline → optimized | remove-effects-missing | minima | flat | 32 | +0 |
| baseline → optimized | remove-many-two | minima | flat | 32 | +0 |
| baseline → optimized | remove-many-duplicates | minima | flat | 32 | +0 |
| baseline → optimized | remove-many-missing | minima | flat | 32 | +0 |
| baseline → optimized | clear-table | minima | flat | 32 | +0 |
| baseline → optimized | clear-table | minima | flat | 1024 | +0 |
| baseline → optimized | clear-table-empty | minima | flat | 32 | +0 |
| baseline → optimized | clear-table-zero-rows | minima | flat | 32 | +0 |
| baseline → optimized | clear-table-zero-edges | minima | flat | 32 | +0 |
| baseline → optimized | clear-table-zero-bytes | minima | flat | 32 | +0 |
| baseline → optimized | clear-table-bound-rows | minima | flat | 32 | +0 |
| baseline → optimized | clear-table-bound-bytes | minima | flat | 32 | +0 |
| baseline → optimized | clear-all | minima | flat | 32 | +0 |
| baseline → optimized | clear-all | minima | flat | 1024 | +0 |
| baseline → optimized | clear-all-empty | minima | flat | 32 | +0 |
| baseline → optimized | clear-all-zero-rows | minima | flat | 32 | +0 |
| baseline → optimized | clear-all-zero-bytes | minima | flat | 32 | +0 |
| baseline → optimized | clear-all-bound-rows | minima | flat | 32 | +0 |
| baseline → optimized | clear-all-bound-bytes | minima | flat | 32 | +0 |
| baseline → optimized | relationship-cascade | minima | flat | 32 | +0 |
| baseline → optimized | relationship-restrict | minima | flat | 32 | +0 |
| baseline → optimized | relationship-null | minima | flat | 32 | +0 |
| baseline → optimized | relationship-null-conflict | minima | flat | 32 | +0 |
| baseline → optimized | relationship-null-grouped | minima | flat | 32 | +0 |
| baseline → optimized | relationship-null-alias | minima | flat | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-rows | minima | flat | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-edges | minima | flat | 32 | +0 |
| baseline → optimized | relationship-cascade-bound-bytes | minima | flat | 32 | +0 |
| baseline → optimized | relationship-cycle-diamond | minima | flat | 32 | +0 |
| baseline → optimized | bind-full-world | minima | flat | 32 | +0 |
| baseline → optimized | create-attach-bind | minima | flat | 32 | +0 |
| baseline → optimized | minima-root | minima | flat | 32 | +0 |
| baseline → optimized | minima-resource-construction | minima | flat | 32 | +0 |
| baseline → optimized | planner-empty | minima | flat | 32 | +0 |
| baseline → optimized | planner-cascade | minima | flat | 32 | +0 |
| baseline → optimized | planner-restrict | minima | flat | 32 | +0 |
| baseline → optimized | planner-null | minima | flat | 32 | +0 |
| baseline → optimized | plan-accessors-empty | minima | flat | 32 | +0 |
| baseline → optimized | plan-accessors-cascade | minima | flat | 32 | +0 |
| baseline → optimized | plan-accessors-restrict | minima | flat | 32 | +0 |
| baseline → optimized | plan-accessors-null | minima | flat | 32 | +0 |
| baseline → optimized | text-empty | minima | flat | 32 | +0 |
| baseline → optimized | text-valid | minima | flat | 32 | +0 |
| baseline → optimized | text-utf8-full | minima | flat | 32 | +0 |
| baseline → optimized | text-overlength | minima | flat | 32 | +0 |
| baseline → optimized | key-codec | minima | flat | 32 | +0 |
| baseline → optimized | component-primary-empty | minima | flat | 32 | +0 |
| baseline → optimized | component-primary | minima | flat | 32 | +0 |
| baseline → optimized | component-primary | minima | flat | 1024 | +0 |
| baseline → optimized | component-composed-five-empty | minima | flat | 32 | +0 |
| baseline → optimized | component-composed-five | minima | flat | 32 | +0 |
| baseline → optimized | component-composed-five | minima | flat | 1024 | +0 |
| baseline → optimized | component-validation | minima | flat | 32 | +0 |
| baseline → optimized | component-projections | minima | flat | 32 | +0 |
| baseline → optimized | component-index-0-empty | minima | flat | 32 | +0 |
| baseline → optimized | component-index-0 | minima | flat | 32 | +0 |
| baseline → optimized | component-index-0 | minima | flat | 1024 | +0 |
| baseline → optimized | component-index-1-empty | minima | flat | 32 | +0 |
| baseline → optimized | component-index-1 | minima | flat | 32 | +0 |
| baseline → optimized | component-index-1 | minima | flat | 1024 | +0 |
| baseline → optimized | component-index-2-empty | minima | flat | 32 | +0 |
| baseline → optimized | component-index-2 | minima | flat | 32 | +0 |
| baseline → optimized | component-index-2 | minima | flat | 1024 | +0 |
| baseline → optimized | component-index-3-empty | minima | flat | 32 | +0 |
| baseline → optimized | component-index-3 | minima | flat | 32 | +0 |
| baseline → optimized | component-index-3 | minima | flat | 1024 | +0 |
| baseline → optimized | component-unique-map | minima | flat | 32 | +0 |
| baseline → optimized | component-unique-set | minima | flat | 32 | +0 |
| baseline → optimized | component-sorted-build | minima | flat | 32 | +0 |
| baseline → optimized | component-grouped-read | minima | flat | 32 | +0 |
| baseline → optimized | migration-20 | minima | flat | 32 | +0 |
| baseline → optimized | migration-20 | minima | flat | 1024 | +0 |
| baseline → optimized | migration-21 | minima | flat | 32 | +0 |
| baseline → optimized | migration-21 | minima | flat | 1024 | +0 |
| baseline → optimized | migration-22 | minima | flat | 32 | +0 |
| baseline → optimized | migration-22 | minima | flat | 1024 | +0 |
| baseline → optimized | migration-23 | minima | flat | 32 | +0 |
| baseline → optimized | migration-24 | minima | flat | 32 | +0 |
| baseline → optimized | migration-24 | minima | flat | 1024 | +0 |
| baseline → optimized | migration-26 | minima | flat | 32 | +0 |
| baseline → optimized | migration-bad-final-parent | minima | flat | 32 | +0 |
| baseline → optimized | migration-bad-final-parent | minima | flat | 1024 | +0 |
| baseline → optimized | migration-late-trap | minima | flat | 32 | +0 |
| baseline → optimized | migration-late-trap | minima | flat | 1024 | +0 |
| baseline → optimized | migration-mapper-refusal | minima | flat | 32 | +0 |
| baseline → optimized | migration-mapper-refusal | minima | flat | 1024 | +0 |
| baseline → optimized | remove-missing-tiny-byte-budget | minima | flat | 32 | +0 |
| baseline → optimized | remove-present-tiny-byte-budget | minima | flat | 32 | +0 |
| baseline → optimized | remove-effects-missing-tiny-byte-budget | minima | flat | 32 | +0 |
| baseline → optimized | remove-effects-present-tiny-byte-budget | minima | flat | 32 | +0 |
