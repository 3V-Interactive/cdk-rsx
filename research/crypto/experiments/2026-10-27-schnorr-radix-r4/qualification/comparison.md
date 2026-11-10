# R4 archived-request screening

Screening only:13 exact archived N100 requests, fresh canister/excluded noop per row. One call per cell; final query/error/proof and three-sample qualification are separate. Whole/body/page views overlap; only whole costs are compared between variants.

| Input | R3 whole | control whole / delta | coefficient whole / delta | rejected-combined whole / delta | selected whole / delta |
| --- | ---: | ---: | ---: | ---: | ---: |
| distinct | 41,122,086 | 41,122,086 / +0 | 40,936,561 / -185,525 | 41,347,795 / +225,709 | 39,643,555 / -1,478,531 |
| ten-shared | 40,901,160 | 40,901,160 / +0 | 40,715,635 / -185,525 | 41,223,589 / +322,429 | 39,509,449 / -1,391,711 |
| ten-groups | 31,803,607 | 31,803,607 / +0 | 31,618,082 / -185,525 | 31,833,991 / +30,384 | 30,578,851 / -1,224,756 |
| ten-shared-scattered | 40,724,750 | 40,724,750 / +0 | 40,539,225 / -185,525 | 41,039,064 / +314,314 | 39,334,014 / -1,390,736 |
| seed1-distinct | 41,058,722 | 41,058,722 / +0 | 40,873,197 / -185,525 | 41,277,871 / +219,149 | 39,580,471 / -1,478,251 |
| seed1-ten-shared | 40,940,630 | 40,940,630 / +0 | 40,755,105 / -185,525 | 41,261,769 / +321,139 | 39,546,279 / -1,394,351 |
| seed1-ten-groups | 31,928,368 | 31,928,368 / +0 | 31,742,843 / -185,525 | 31,960,708 / +32,340 | 30,697,918 / -1,230,450 |
| seed2-distinct | 40,971,098 | 40,971,098 / +0 | 40,785,573 / -185,525 | 41,191,238 / +220,140 | 39,496,358 / -1,474,740 |
| seed2-ten-shared | 40,468,760 | 40,468,760 / +0 | 40,283,235 / -185,525 | 40,776,643 / +307,883 | 39,085,363 / -1,383,397 |
| seed2-ten-groups | 31,706,812 | 31,706,812 / +0 | 31,521,287 / -185,525 | 31,737,896 / +31,084 | 30,487,166 / -1,219,646 |
| seed3-distinct | 41,015,150 | 41,015,150 / +0 | 40,829,625 / -185,525 | 41,234,949 / +219,799 | 39,537,369 / -1,477,781 |
| seed3-ten-shared | 40,381,766 | 40,381,766 / +0 | 40,196,241 / -185,525 | 40,685,859 / +304,093 | 38,998,719 / -1,383,047 |
| seed3-ten-groups | 31,766,673 | 31,766,673 / +0 | 31,581,148 / -185,525 | 31,798,161 / +31,488 | 30,544,821 / -1,221,852 |

Negative deltas save whole-call instructions. Request hashes, exact three-seed means, module/source identities and raw body/page views are in comparison.json.
