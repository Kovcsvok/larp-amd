# larpcity/larp: changes captured 2026-12-09

Source branch: `main`
Archived tip: `9135afc812c1e42a41f1f9ef49b0fd6ad336aa4a`

## test(gpu/readbacks): wait for an uncontested Equal in the seqlock concurrency test (#3565)

- Commit: `7e484178ec24da37b356003503a1a73b6405e6aa`
- Date: 2026-12-08T11:06:44Z
- Files:
  - `M	crates/larp-gpu/src/copyback/readbacks/tests.rs`

Exact patch: [`7e484178ec24da37b356003503a1a73b6405e6aa.patch`](../patches/larpcity-larp/7e484178ec24da37b356003503a1a73b6405e6aa.patch)

## fix(shader): round a reciprocal that feeds a rounding correctly so SSR reflections stop resolving in 4x4 squares (#3251)

- Commit: `9b3d8db98e5dfaf9c646808f9e05158765c2f9dc`
- Date: 2026-12-08T12:26:16Z
- Files:
  - `M	crates/larp-shader/src/emit/lower.rs`

Exact patch: [`9b3d8db98e5dfaf9c646808f9e05158765c2f9dc.patch`](../patches/larpcity-larp/9b3d8db98e5dfaf9c646808f9e05158765c2f9dc.patch)

## diag(gpu): log placed-view table fill in release builds (#3901)

- Commit: `a832093c05da0d8dd28c70ad0251b0569ab690c3`
- Date: 2026-12-08T16:55:30Z
- Files:
  - `M	crates/larp-gpu/src/descriptor.rs`
  - `M	crates/larp-gpu/src/host.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`a832093c05da0d8dd28c70ad0251b0569ab690c3.patch`](../patches/larpcity-larp/a832093c05da0d8dd28c70ad0251b0569ab690c3.patch)

## fix(gpu/pipeline): pass over stale NVIDIA static-sampler blobs with a generation tag (#2206)

- Commit: `70807aab90e40972406b7b3048ba833606a2f459`
- Date: 2026-12-08T17:46:18Z
- Files:
  - `M	crates/larp-gpu/src/pipeline/samplers.rs`

Exact patch: [`70807aab90e40972406b7b3048ba833606a2f459.patch`](../patches/larpcity-larp/70807aab90e40972406b7b3048ba833606a2f459.patch)

## fix(shader): stair-stepped tiled shadow edges on 32-lane NVIDIA (ten shaders as lane pairs) (#2586)

- Commit: `d0522978088efdbd2271aade6f55661d0aa9ef57`
- Date: 2026-12-08T18:13:15Z
- Files:
  - `M	crates/larp-shader/src/emit/by_hash/whole.rs`
  - `A	crates/larp-shader/tests/tiled_shadows.rs`

Exact patch: [`d0522978088efdbd2271aade6f55661d0aa9ef57.patch`](../patches/larpcity-larp/d0522978088efdbd2271aade6f55661d0aa9ef57.patch)

## perf(dstorage): read archives about 4x faster by giving each worker a file handle of its own (#3951)

- Commit: `447b9cb12d82df989f1f4181709ff635d5ddc605`
- Date: 2026-12-08T18:25:07Z
- Files:
  - `M	crates/larp-hle/src/modules/dstorage.rs`

Exact patch: [`447b9cb12d82df989f1f4181709ff635d5ddc605.patch`](../patches/larpcity-larp/447b9cb12d82df989f1f4181709ff635d5ddc605.patch)

## perf(gpu): sweep descriptor stage tables incrementally outside submit lock (#3986)

- Commit: `e33e3692b13d3ae0d64a56a85693dbfaa747dc45`
- Date: 2026-12-08T19:56:03Z
- Files:
  - `M	crates/larp-gpu/src/descriptor/stage.rs`
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`e33e3692b13d3ae0d64a56a85693dbfaa747dc45.patch`](../patches/larpcity-larp/e33e3692b13d3ae0d64a56a85693dbfaa747dc45.patch)

## fix(input): make Classic PC aircraft throttle work with W and S (#3864)

- Commit: `4cca837568d80d2fc18f9d56168821ad0c1f9eed`
- Date: 2026-12-08T20:07:15Z
- Files:
  - `M	crates/larp-hle/src/modules/gameinput/mouse.rs`
  - `M	crates/larp-hle/src/vehicle.rs`
  - `M	docs/controls-and-input.md`
  - `M	docs/controls.example.ini`

Exact patch: [`4cca837568d80d2fc18f9d56168821ad0c1f9eed.patch`](../patches/larpcity-larp/4cca837568d80d2fc18f9d56168821ad0c1f9eed.patch)

## fix(shader): fix black and flickering objects on NVIDIA (stale user data in mesh-shader pipelines, #433) (#2811)

- Commit: `038c34ec15f6b2d7be508ca55ac2107bce38ffdd`
- Date: 2026-12-08T21:57:33Z
- Files:
  - `M	crates/larp-gpu/src/draw.rs`
  - `M	crates/larp-gpu/src/host.rs`
  - `M	crates/larp-gpu/src/pipeline/manifest.rs`
  - `M	crates/larp-gpu/src/shader_cache.rs`
  - `M	crates/larp-shader/src/emit/bitcode.rs`
  - `M	crates/larp-shader/src/emit/buffer_tests.rs`
  - `M	crates/larp-shader/src/emit/lower.rs`
  - `M	crates/larp-shader/src/emit/lower/perm.rs`
  - `M	crates/larp-shader/src/emit/mod.rs`
  - `M	crates/larp-shader/src/emit/shader.rs`
  - `M	crates/larp-shader/tests/page_boundaries/dispatch.rs`

Exact patch: [`038c34ec15f6b2d7be508ca55ac2107bce38ffdd.patch`](../patches/larpcity-larp/038c34ec15f6b2d7be508ca55ac2107bce38ffdd.patch)

## Shaders: the tiled shadow programs translate exactly on 32-lane hosts (#432)

- Commit: `2fb7dd361ce79b3435ecc588574a5b20a5040785`
- Date: 2026-12-09T00:51:09Z
- Files:
  - `M	crates/larp-shader/src/emit/by_hash.rs`
  - `M	crates/larp-shader/src/emit/by_hash/stripped_gone.rs`
  - `M	crates/larp-shader/src/emit/by_hash/whole.rs`
  - `M	crates/larp-shader/src/ir.rs`
  - `A	crates/larp-shader/src/ir/tests.rs`
  - `M	crates/larp-shader/src/lib.rs`

Exact patch: [`2fb7dd361ce79b3435ecc588574a5b20a5040785.patch`](../patches/larpcity-larp/2fb7dd361ce79b3435ecc588574a5b20a5040785.patch)

## Merge pull request #4129 from larpcity/release/v1.3.0-integration

- Commit: `9135afc812c1e42a41f1f9ef49b0fd6ad336aa4a`
- Date: 2026-12-09T08:10:14+05:30
- Files:

Exact patch: [`9135afc812c1e42a41f1f9ef49b0fd6ad336aa4a.patch`](../patches/larpcity-larp/9135afc812c1e42a41f1f9ef49b0fd6ad336aa4a.patch)

