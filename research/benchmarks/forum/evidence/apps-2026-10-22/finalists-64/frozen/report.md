# Final forum application variants

Original64/dashboard32/heavy16. Complete instructions include page fees. Means use public calls except the five-call discussion interaction. Stable fees unavailable on this pin remain null.

The full-API candidate retains exact likes, unlike and personalized reads. Every original response digest and final counter matches the recorded64 control.

| Method | Unit | Baseline complete M | Exact candidate M | Delta % | Candidate heap fee M |
| --- | --- | ---: | ---: | ---: | ---: |
| noop | public-call | 0.163 | 0.163 | 0.00 | 0.160 |
| stats-read | public-call | 0.250 | 0.250 | 0.00 | 0.240 |
| register | public-call | 2.211 | 2.156 | -2.52 | 2.078 |
| profile-update | public-call | 1.948 | 1.796 | -7.77 | 1.746 |
| category-create | public-call | 1.679 | 1.690 | 0.62 | 1.657 |
| topic-create | public-call | 3.661 | 2.799 | -23.55 | 2.719 |
| reply | public-call | 3.179 | 2.430 | -23.56 | 2.371 |
| post-edit-grow | public-call | 2.076 | 1.817 | -12.48 | 1.742 |
| like-add | public-call | 1.806 | 1.035 | -42.65 | 1.021 |
| like-idempotent | public-call | 1.568 | 0.874 | -44.24 | 0.861 |
| like-remove | public-call | 1.816 | 1.035 | -42.98 | 1.021 |
| watch-add | public-call | 1.483 | 0.975 | -34.26 | 0.960 |
| read-advance | public-call | 1.830 | 1.095 | -40.17 | 1.080 |
| watch-remove | public-call | 1.499 | 0.992 | -33.81 | 0.978 |
| topic-lock | public-call | 1.160 | 0.812 | -30.06 | 0.800 |
| topic-unlock | public-call | 1.160 | 0.812 | -30.06 | 0.800 |
| post-hide | public-call | 1.117 | 0.812 | -27.35 | 0.800 |
| post-unhide | public-call | 1.117 | 0.812 | -27.35 | 0.800 |
| user-get | public-call | 0.632 | 0.507 | -19.71 | 0.482 |
| post-get | public-call | 1.531 | 0.907 | -40.74 | 0.858 |
| topic-read | public-call | 2.256 | 1.524 | -32.46 | 1.134 |
| category-feed | public-call | 1.849 | 1.216 | -34.27 | 1.011 |
| global-feed | public-call | 0.965 | 0.708 | -26.61 | 0.492 |
| author-posts | public-call | 5.147 | 3.492 | -32.14 | 3.115 |
| dashboard | public-call | 4.051 | 3.336 | -17.64 | 3.053 |
| content-audit | public-call | 155.019 | 116.829 | -24.64 | 7.950 |
| topic-reconciliation | public-call | 36.413 | 33.176 | -8.89 | 2.740 |
| author-rollup | public-call | 74.104 | 67.002 | -9.58 | 5.670 |
| mixed-discussion | interaction | 10.807 | 7.132 | -34.01 | 6.603 |

The next pair shares an append-only counts-only API. Unlike is omitted. Bloom can reject a legitimate first like as possibly seen; accepted counts and derived fields therefore use each artifact’s own exact command model.

| Method | Unit | Exact counts4 M | Native Bloom M | Bloom delta % | Counts4 / Bloom heap fee M |
| --- | --- | ---: | ---: | ---: | ---: |
| noop | public-call | 0.163 | 0.163 | 0.00 | 0.160 / 0.160 |
| stats-read | public-call | 0.251 | 0.251 | 0.00 | 0.240 / 0.240 |
| register | public-call | 2.156 | 2.156 | 0.00 | 2.078 / 2.078 |
| profile-update | public-call | 1.796 | 1.796 | 0.00 | 1.746 / 1.746 |
| category-create | public-call | 1.690 | 1.690 | 0.00 | 1.657 / 1.657 |
| topic-create | public-call | 2.799 | 2.795 | -0.13 | 2.719 / 2.716 |
| reply | public-call | 2.430 | 2.429 | -0.04 | 2.371 / 2.371 |
| post-edit-grow | public-call | 1.817 | 1.816 | -0.06 | 1.742 / 1.742 |
| like-add | public-call | 1.035 | 1.035 | 0.01 | 1.021 / 1.021 |
| like-idempotent | public-call | 0.875 | 0.875 | 0.02 | 0.861 / 0.861 |
| like-remove | SKIPPED | — | — | — | — |
| watch-add | public-call | 0.975 | 0.975 | 0.00 | 0.960 / 0.960 |
| read-advance | public-call | 1.095 | 1.095 | 0.00 | 1.080 / 1.080 |
| watch-remove | public-call | 0.992 | 0.992 | 0.00 | 0.978 / 0.978 |
| topic-lock | public-call | 0.812 | 0.812 | 0.00 | 0.800 / 0.800 |
| topic-unlock | public-call | 0.812 | 0.812 | 0.00 | 0.800 / 0.800 |
| post-hide | public-call | 0.812 | 0.812 | 0.00 | 0.800 / 0.800 |
| post-unhide | public-call | 0.812 | 0.812 | 0.00 | 0.800 / 0.800 |
| user-get | public-call | 0.507 | 0.507 | 0.00 | 0.482 / 0.482 |
| post-get | public-call | 0.524 | 0.524 | 0.00 | 0.480 / 0.480 |
| topic-read | public-call | 1.132 | 1.132 | 0.00 | 0.756 / 0.756 |
| category-feed | public-call | 1.216 | 1.216 | 0.00 | 1.011 / 1.011 |
| global-feed | public-call | 0.708 | 0.708 | 0.00 | 0.492 / 0.492 |
| author-posts | public-call | 2.380 | 2.380 | 0.00 | 2.018 / 2.018 |
| dashboard | public-call | 3.336 | 3.336 | 0.00 | 3.053 / 3.053 |
| content-audit | public-call | 116.796 | 116.797 | 0.00 | 7.950 / 7.950 |
| topic-reconciliation | public-call | 33.176 | 33.176 | 0.00 | 2.740 / 2.740 |
| author-rollup | public-call | 67.002 | 67.002 | 0.00 | 5.670 / 5.670 |
| mixed-discussion | interaction | 6.406 | 6.406 | 0.00 | 5.897 / 5.897 |
