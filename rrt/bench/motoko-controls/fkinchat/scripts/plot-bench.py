#!/usr/bin/env python3
"""Plot saved benchmark cases; requires matplotlib. No replica interaction."""
import argparse
import gzip
import json
from pathlib import Path

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt


def read_case(path):
    opener = gzip.open if path.suffix == ".gz" else open
    with opener(path, "rt") as handle:
        case = json.load(handle)
    if "run" not in case:
        raise ValueError(f"Expected a per-case report: {path}")
    return case


def rolling_rate(series, field, window=8):
    rates = []
    for index, row in enumerate(series):
        prior = series[index - window] if index >= window else None
        before_count = prior[field] if prior else 0
        before_time = prior["elapsedMillis"] if prior else 0
        rates.append((row[field] - before_count) * 1000 / (row["elapsedMillis"] - before_time))
    return rates


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reports", nargs="+", type=Path)
    parser.add_argument("--output-prefix", type=Path, required=True)
    args = parser.parse_args()
    cases = sorted((read_case(path) for path in args.reports),
                   key=lambda case: (case["run"]["userCount"], case["run"]["ratePerSubnet"]))
    common_settings = len({(case["run"]["ratePerSubnet"], case["manifest"]["configuration"]["callbacks"])
                           for case in cases}) == 1
    figure, axes = plt.subplots(3, 1, figsize=(11, 9), sharex=True, layout="constrained")
    colors = plt.get_cmap("tab10")
    for index, case in enumerate(cases):
        run = case["run"]
        config = case["manifest"]["configuration"]
        series = run["series"]
        seconds = [row["elapsedMillis"] / 1000 for row in series]
        label = f'{run["userCount"]:,} users'
        if not common_settings:
            label += f'; {run["ratePerSubnet"]:,}/s/subnet; callbacks {config["callbacks"]}'
        color = colors(index % 10)
        axes[0].plot(seconds, rolling_rate(series, "committed"), color=color, label=label)
        axes[1].plot(seconds, rolling_rate(series, "completed"), color=color)
        axes[2].plot(seconds, [row["backlog"] for row in series], color=color)
    for axis in axes:
        axis.grid(alpha=0.2)
        axis.set_ylim(bottom=0)
        axis.ticklabel_format(axis="y", style="plain")
    offered = {case["run"]["offeredPerSecond"] for case in cases}
    if len(offered) == 1:
        for axis in axes[:2]:
            axis.axhline(next(iter(offered)), color="#444444", linestyle=":", linewidth=1)
    starts = {case["run"]["warmupRounds"] * case["manifest"]["configuration"]["roundMillis"] / 1000 for case in cases}
    stops = {case["run"]["feedRounds"] * case["manifest"]["configuration"]["roundMillis"] / 1000 for case in cases}
    if len(starts) == len(stops) == 1:
        start, stop = next(iter(starts)), next(iter(stops))
        for axis in axes:
            axis.axvspan(start, stop, color="#2a9d8f", alpha=0.07)
            axis.axvline(start, color="#777777", linestyle="--", linewidth=0.8)
            axis.axvline(stop, color="#777777", linestyle="--", linewidth=0.8)
        axes[0].text((start + stop) / 2, 0.97, "Measurement window", transform=axes[0].get_xaxis_transform(), ha="center", va="top", fontsize=9)
    axes[0].set_ylabel("Unique message commits/s")
    axes[1].set_ylabel("Completed workflows/s")
    axes[2].set_ylabel("Unfinished messages\n(ingress queue + workflows)")
    axes[2].set_xlabel("Simulated seconds from first arrival")
    axes[0].legend(loc="lower left", bbox_to_anchor=(0, 1.01), fontsize=9,
                   ncol=4 if common_settings else 2, frameon=False)
    figure.suptitle("Chat delivery across 8 subnets × 8 canisters\nRates averaged over 8 replica rounds; simulated time, not host throughput", fontsize=13)
    args.output_prefix.parent.mkdir(parents=True, exist_ok=True)
    for extension in ("svg", "png"):
        destination = args.output_prefix.with_suffix("." + extension)
        figure.savefig(destination, dpi=150)
        print(destination)
    plt.close(figure)


if __name__ == "__main__":
    main()
