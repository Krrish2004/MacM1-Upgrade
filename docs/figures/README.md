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
