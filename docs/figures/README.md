# Rebuild the figures

Run from this directory on macOS with Sculta 0.4.8-dev and the system image utility. Readers need only the committed PNGs.

```sh
sculta eval --strict --critique --scene --render air.png --view iso --size 800 air.sculta
tmp=$(mktemp -d)
sculta eval --strict --critique --scene --render "$tmp/workers.png" --view front --size 1024 workers.sculta
sips -c 350 1024 "$tmp/workers.png" --out workers.png
```

- [Laptop](air.sculta) is a concept illustration. The upper and lower screen bars use the [before and after compressor medians](../../evidence/optimization/intervals.csv) with the same origin and scale. Use the [table](../RESULTS.md) for precise values.
- [Worker chart](workers.sculta) uses the unrounded [pass medians](../../evidence/hardware/passes.csv) at 100 scene units per second. Check the front view for a shared baseline and groups of one, four and eight marks. Cropping removes blank margins.

## Before and after comparisons

[LinkedIn portrait, 1200 × 1500](linkedin.png) · [README landscape, 1680 × 960](readme.png)

Run `./render.zsh` here with Sculta 0.4.8-dev, macOS Perl and Google Chrome installed in Applications. The script combines the chassis in [air.sculta](air.sculta) with [cpu.sculta](cpu.sculta), renders two strict isometric scenes and uses the [local layout](layout.html) to composite the typography and bars. No external fonts or images are fetched.

Each illuminated tile represents one requested worker. The CPU comparison uses [synthetic passes](../../evidence/hardware/passes.csv). The two lower charts show separate [compile trials](../../evidence/hardware/build-trials.csv) and [memory captures](../../evidence/optimization/intervals.csv). Bars share a zero within each pair. M preserves the unit reported by top. If evidence changes, update the labels and ratios in the layout and review both PNGs against the [results](../RESULTS.md) before publishing.
