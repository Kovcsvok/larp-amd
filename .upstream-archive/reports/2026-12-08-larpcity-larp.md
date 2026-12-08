# larpcity/larp: changes captured 2026-12-08

Source branch: `main`
Archived tip: `06c7b8573e2062678a3f8ee3e463ee9abffc2d48`

## gpu: read LARP_D3D12_DEBUG=0 and LARP_D3D12_GBV=0 as off (#774)

- Commit: `1e2ebf4483e285aca6afb0190fa5475a81320d6c`
- Date: 2026-12-07T04:39:31+05:30
- Files:
  - `M	Cargo.lock`
  - `M	crates/larp-core/Cargo.toml`
  - `M	crates/larp-core/src/lib.rs`
  - `A	crates/larp-core/src/switch.rs`
  - `M	crates/larp-gpu/src/host.rs`
  - `M	crates/larp-gpu/src/pipeline/make.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`1e2ebf4483e285aca6afb0190fa5475a81320d6c.patch`](../patches/larpcity-larp/1e2ebf4483e285aca6afb0190fa5475a81320d6c.patch)

## Merge pull request #1447 from ExzoTikStyle/perf/lazy-touch-and-submit-cleanup

- Commit: `796e04226d1e19f2dae61630207ce60cc0eabc3f`
- Date: 2026-12-07T02:21:08+03:00
- Files:

Exact patch: [`796e04226d1e19f2dae61630207ce60cc0eabc3f.patch`](../patches/larpcity-larp/796e04226d1e19f2dae61630207ce60cc0eabc3f.patch)

## Merge pull request #1541 from ExzoTikStyle/perf/gameinput-stats-debug-gate

- Commit: `7811930004d83a394c09bc4ac6a087c445268f16`
- Date: 2026-12-07T02:21:22+03:00
- Files:

Exact patch: [`7811930004d83a394c09bc4ac6a087c445268f16.patch`](../patches/larpcity-larp/7811930004d83a394c09bc4ac6a087c445268f16.patch)

## perf(shader): compact replacement lookup keys (#1679)

- Commit: `031bc17a4fbdd1f2452f4097c35cb0f534d72ef6`
- Date: 2026-12-07T05:12:43+05:30
- Files:
  - `M	crates/larp-gpu/src/shader_replace.rs`

Exact patch: [`031bc17a4fbdd1f2452f4097c35cb0f534d72ef6.patch`](../patches/larpcity-larp/031bc17a4fbdd1f2452f4097c35cb0f534d72ef6.patch)

## perf(pipeline): report cumulative in-play creations and blocked wait time (#1560)

- Commit: `0032e3db4aafcbe00d614d7bf012bf03641b1294`
- Date: 2026-12-07T05:13:28+05:30
- Files:
  - `M	crates/larp-gpu/src/pipeline/blobs.rs`
  - `M	crates/larp-gpu/src/pipeline/blobs/tests.rs`
  - `M	crates/larp-gpu/src/pipeline/make.rs`

Exact patch: [`0032e3db4aafcbe00d614d7bf012bf03641b1294.patch`](../patches/larpcity-larp/0032e3db4aafcbe00d614d7bf012bf03641b1294.patch)

## perf(larp-hle): add opt-in worker wait polling (#1629)

- Commit: `bc426bfc8da5ae5fb358704dd285b1180bc156f7`
- Date: 2026-12-07T05:13:33+05:30
- Files:
  - `M	crates/larp-hle/src/modules/waits.rs`
  - `M	docs/faq.md`

Exact patch: [`bc426bfc8da5ae5fb358704dd285b1180bc156f7.patch`](../patches/larpcity-larp/bc426bfc8da5ae5fb358704dd285b1180bc156f7.patch)

## perf(hle/dstorage): fix HoL staging blocking with fairness bound and cap workers by installed RAM (#1549)

- Commit: `a9a94f50527cf1815afe2d25f6a57c2f4a9d4aeb`
- Date: 2026-12-07T02:45:25+03:00
- Files:
  - `M	crates/larp-hle/Cargo.toml`
  - `M	crates/larp-hle/src/modules/dstorage.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`a9a94f50527cf1815afe2d25f6a57c2f4a9d4aeb.patch`](../patches/larpcity-larp/a9a94f50527cf1815afe2d25f6a57c2f4a9d4aeb.patch)

## perf(formats): optimize 3D thick mip-chain tiling and cache block log2 (#1436)

- Commit: `e108d24787e4010a8d94029b39a600fe348ec87e`
- Date: 2026-12-06T23:47:47Z
- Files:
  - `M	crates/larp-formats/src/texture.rs`

Exact patch: [`e108d24787e4010a8d94029b39a600fe348ec87e.patch`](../patches/larpcity-larp/e108d24787e4010a8d94029b39a600fe348ec87e.patch)

## pipeline: a quad mask variant never holds the title's frame, and stays made once made (#1640)

- Commit: `d241fd198b9fe920ec6969db77505736872bf6e3`
- Date: 2026-12-07T05:18:20+05:30
- Files:
  - `M	crates/larp-gpu/src/pipeline/make.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`d241fd198b9fe920ec6969db77505736872bf6e3.patch`](../patches/larpcity-larp/d241fd198b9fe920ec6969db77505736872bf6e3.patch)

## perf(audio,formats,files): reuse scratch buffers and speed up XMA/DSP hot paths (#1585)

- Commit: `99dfaf2810153963bcf3ead0cef777df1a1d965e`
- Date: 2026-12-06T23:49:23Z
- Files:
  - `M	crates/larp-formats/src/bcpack.rs`
  - `M	crates/larp-formats/src/xma.rs`
  - `M	crates/larp-hle/src/modules/apu.rs`
  - `M	crates/larp-hle/src/modules/audio.rs`
  - `M	crates/larp-hle/src/modules/dsp.rs`
  - `M	crates/larp-hle/src/modules/files.rs`

Exact patch: [`99dfaf2810153963bcf3ead0cef777df1a1d965e.patch`](../patches/larpcity-larp/99dfaf2810153963bcf3ead0cef777df1a1d965e.patch)

## run: apply LARP_HOST_NAME before the menu's NVIDIA query, which loads the winmm.dll proxy (#1751)

- Commit: `bf53ca5d0a249dcb73e5353830d1493288cc82ad`
- Date: 2026-12-07T02:58:55+03:00
- Files:
  - `M	apps/larp/src/host_name.rs`
  - `M	apps/larp/src/main.rs`

Exact patch: [`bf53ca5d0a249dcb73e5353830d1493288cc82ad.patch`](../patches/larpcity-larp/bf53ca5d0a249dcb73e5353830d1493288cc82ad.patch)

## Merge pull request #1691 from aptenstudio/fix/water-reflection-artifacts

- Commit: `e6a5d5447be778ad1f02d4435d242922aa66cbc4`
- Date: 2026-12-07T01:24:54+01:00
- Files:

Exact patch: [`e6a5d5447be778ad1f02d4435d242922aa66cbc4.patch`](../patches/larpcity-larp/e6a5d5447be778ad1f02d4435d242922aa66cbc4.patch)

## Merge pull request #1767 from larpcity/chore/ci-codeowners-hardening

- Commit: `6f59ee740d1b40c15484eeecbcb79a2ac63db07e`
- Date: 2026-12-07T00:56:13Z
- Files:

Exact patch: [`6f59ee740d1b40c15484eeecbcb79a2ac63db07e.patch`](../patches/larpcity-larp/6f59ee740d1b40c15484eeecbcb79a2ac63db07e.patch)

## perf(shader): lazy whole_blocks, flat pdom, batched split_join, and InstSet::remove guard (#1769)

- Commit: `2d63cd79f312485381d2c45364ac6eadfc1e4515`
- Date: 2026-12-07T06:30:19+05:30
- Files:
  - `M	crates/larp-shader/src/emit/bitcode/opt.rs`
  - `M	crates/larp-shader/src/emit/lower.rs`
  - `M	crates/larp-shader/src/emit/mod.rs`
  - `M	crates/larp-shader/src/structure.rs`

Exact patch: [`2d63cd79f312485381d2c45364ac6eadfc1e4515.patch`](../patches/larpcity-larp/2d63cd79f312485381d2c45364ac6eadfc1e4515.patch)

## docs: add AGENTS.md for strict PR, review, and issue-triage guidelines (#1833)

- Commit: `752d149db4d0cad0617f0d5699e704afeef2f012`
- Date: 2026-12-07T01:21:27Z
- Files:
  - `A	AGENTS.md`

Exact patch: [`752d149db4d0cad0617f0d5699e704afeef2f012.patch`](../patches/larpcity-larp/752d149db4d0cad0617f0d5699e704afeef2f012.patch)

## card times: name the upscalers and frame generation's input copies (#1135)

- Commit: `6ef5191d8843790b4d8072820bdcdd64d4307106`
- Date: 2026-12-07T01:26:02Z
- Files:
  - `M	crates/larp-gpu/src/cardzones.rs`
  - `M	crates/larp-gpu/src/dlss.rs`
  - `M	crates/larp-gpu/src/dlssfg.rs`
  - `M	crates/larp-gpu/src/fsr.rs`
  - `M	crates/larp-gpu/src/hudless.rs`

Exact patch: [`6ef5191d8843790b4d8072820bdcdd64d4307106.patch`](../patches/larpcity-larp/6ef5191d8843790b4d8072820bdcdd64d4307106.patch)

## chore(ci): add automated Radicle P2P mirror workflow (push + 6h cron) (#1892)

- Commit: `c99d27961e15ba5434be19a608e41d797d1564fb`
- Date: 2026-12-07T07:51:41+05:30
- Files:
  - `A	.github/workflows/radicle-mirror.yml`

Exact patch: [`c99d27961e15ba5434be19a608e41d797d1564fb.patch`](../patches/larpcity-larp/c99d27961e15ba5434be19a608e41d797d1564fb.patch)

## fix(ci): explicitly connect to public Radicle seeds before cloning in mirror workflow (#1894)

- Commit: `8ab799e2cc4a4735a8063a4628e1a5f23b22aacf`
- Date: 2026-12-07T07:53:09+05:30
- Files:
  - `M	.github/workflows/radicle-mirror.yml`

Exact patch: [`8ab799e2cc4a4735a8063a4628e1a5f23b22aacf.patch`](../patches/larpcity-larp/8ab799e2cc4a4735a8063a4628e1a5f23b22aacf.patch)

## fix(ci): cache Radicle storage, set 180s fetchTimeout, and bound seed connect timeouts (#1901)

- Commit: `6cfda4503eb3b5f97efca8250f678d85c80a2d27`
- Date: 2026-12-07T08:01:11+05:30
- Files:
  - `M	.github/workflows/radicle-mirror.yml`

Exact patch: [`6cfda4503eb3b5f97efca8250f678d85c80a2d27.patch`](../patches/larpcity-larp/6cfda4503eb3b5f97efca8250f678d85c80a2d27.patch)

## fix(ci): use explicit sec units for rad --timeout flags and drop deprecated seed alias (#1904)

- Commit: `0cef672fa432d636c58cd2cf22f9eea7a988d0c5`
- Date: 2026-12-07T08:03:21+05:30
- Files:
  - `M	.github/workflows/radicle-mirror.yml`

Exact patch: [`0cef672fa432d636c58cd2cf22f9eea7a988d0c5.patch`](../patches/larpcity-larp/0cef672fa432d636c58cd2cf22f9eea7a988d0c5.patch)

## fix(gpu): one static sampler order in every run on Windows NVIDIA (#1858)

- Commit: `3a4c0c7829b8d07d7fb9cdcdf45763f685686468`
- Date: 2026-12-07T08:18:49+05:30
- Files:
  - `M	crates/larp-gpu/src/host.rs`
  - `M	crates/larp-gpu/src/pipeline.rs`
  - `M	crates/larp-gpu/src/pipeline/host.rs`
  - `A	crates/larp-gpu/src/pipeline/samplers.rs`

Exact patch: [`3a4c0c7829b8d07d7fb9cdcdf45763f685686468.patch`](../patches/larpcity-larp/3a4c0c7829b8d07d7fb9cdcdf45763f685686468.patch)

## fix(shader-replace): find target\shader-replace from a plain cargo build (#1897)

- Commit: `16a6aa1ff575a852311550f4ecc712c8a19d0101`
- Date: 2026-12-07T03:20:47Z
- Files:
  - `M	crates/larp-gpu/src/shader_replace.rs`
  - `M	docs/troubleshooting-and-crashes.md`

Exact patch: [`16a6aa1ff575a852311550f4ecc712c8a19d0101.patch`](../patches/larpcity-larp/16a6aa1ff575a852311550f4ecc712c8a19d0101.patch)

## i18n: add full Russian localization (locales/ru.json) (#355)

- Commit: `047666f876b4eb9c279be273461c7735c111730f`
- Date: 2026-12-07T09:39:51+05:30
- Files:
  - `M	README.md`
  - `M	apps/larp/src/main.rs`
  - `M	crates/larp-core/src/i18n.rs`
  - `M	crates/larp-game/src/settings.rs`
  - `M	crates/larp-hle/src/settings.rs`
  - `M	docs/environment-variables.md`
  - `A	locales/ru.json`

Exact patch: [`047666f876b4eb9c279be273461c7735c111730f.patch`](../patches/larpcity-larp/047666f876b4eb9c279be273461c7735c111730f.patch)

## docs: explain unsupported mesh shader hosts (#411)

- Commit: `8f8bd08dccfcd6a6d7a37f02173d3f704e79996e`
- Date: 2026-12-07T09:40:04+05:30
- Files:
  - `M	docs/troubleshooting-and-crashes.md`

Exact patch: [`8f8bd08dccfcd6a6d7a37f02173d3f704e79996e.patch`](../patches/larpcity-larp/8f8bd08dccfcd6a6d7a37f02173d3f704e79996e.patch)

## docs: document Focus key binding (#458)

- Commit: `3c8f8b930362ae548b447c51d73a18d5258cef59`
- Date: 2026-12-07T09:40:10+05:30
- Files:
  - `M	docs/controls-and-input.md`
  - `M	docs/controls.example.ini`

Exact patch: [`3c8f8b930362ae548b447c51d73a18d5258cef59.patch`](../patches/larpcity-larp/3c8f8b930362ae548b447c51d73a18d5258cef59.patch)

## docs: clarify lens flare and vignette controls (#494)

- Commit: `b41482ce4a6cd0a307e45c59f8c007513440480b`
- Date: 2026-12-07T09:40:16+05:30
- Files:
  - `M	docs/faq.md`

Exact patch: [`b41482ce4a6cd0a307e45c59f8c007513440480b.patch`](../patches/larpcity-larp/b41482ce4a6cd0a307e45c59f8c007513440480b.patch)

## docs: link device-removal diagnostics from FAQ (#502)

- Commit: `7ae20638748356ad8e7dcf152d6688d032aa9246`
- Date: 2026-12-07T09:40:22+05:30
- Files:
  - `M	docs/faq.md`

Exact patch: [`7ae20638748356ad8e7dcf152d6688d032aa9246.patch`](../patches/larpcity-larp/7ae20638748356ad8e7dcf152d6688d032aa9246.patch)

## feat(gpu): log streamed-memory hand-outs refused for the budget at INFO (#375) (#631)

- Commit: `950729da4958169949a42330722828386d1d21bd`
- Date: 2026-12-07T09:48:55+05:30
- Files:
  - `M	crates/larp-gpu/src/pager.rs`

Exact patch: [`950729da4958169949a42330722828386d1d21bd.patch`](../patches/larpcity-larp/950729da4958169949a42330722828386d1d21bd.patch)

## fix(settings): take the upscaler_mode names in LARP_UPSCALER_SCALE (#663) (#686)

- Commit: `244b8de5acb526024ab2e71113eab73f5c61fc8a`
- Date: 2026-12-07T09:49:00+05:30
- Files:
  - `M	crates/larp-hle/src/settings.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`244b8de5acb526024ab2e71113eab73f5c61fc8a.patch`](../patches/larpcity-larp/244b8de5acb526024ab2e71113eab73f5c61fc8a.patch)

## Coalesce concurrent misses for the same shader cache key (#687)

- Commit: `631c53958c40f32fb8bd5778bcdb237a627c79f9`
- Date: 2026-12-07T09:49:06+05:30
- Files:
  - `M	crates/larp-pipeline/src/cache.rs`

Exact patch: [`631c53958c40f32fb8bd5778bcdb237a627c79f9.patch`](../patches/larpcity-larp/631c53958c40f32fb8bd5778bcdb237a627c79f9.patch)

## docs: name the upscaler_mode key in the Series S boot crash fix (#702)

- Commit: `e7e305ea430cd9d9bb1a84750c7ff4c1741f364b`
- Date: 2026-12-07T09:49:12+05:30
- Files:
  - `M	docs/troubleshooting-and-crashes.md`

Exact patch: [`e7e305ea430cd9d9bb1a84750c7ff4c1741f364b.patch`](../patches/larpcity-larp/e7e305ea430cd9d9bb1a84750c7ff4c1741f364b.patch)

## audio: keep the XMA carry host-side, only a marker in the overlap buffer (#722)

- Commit: `29ba7abf82bbf37dc6797fbd1c85cd5e14c0f7b8`
- Date: 2026-12-07T09:49:20+05:30
- Files:
  - `M	crates/larp-hle/src/modules/audio.rs`

Exact patch: [`29ba7abf82bbf37dc6797fbd1c85cd5e14c0f7b8.patch`](../patches/larpcity-larp/29ba7abf82bbf37dc6797fbd1c85cd5e14c0f7b8.patch)

## docs: name the phone audio fix version precisely (#789)

- Commit: `78da089775affcf8c1d6a96fb50a3061040cdffe`
- Date: 2026-12-07T09:49:28+05:30
- Files:
  - `M	README.md`

Exact patch: [`78da089775affcf8c1d6a96fb50a3061040cdffe.patch`](../patches/larpcity-larp/78da089775affcf8c1d6a96fb50a3061040cdffe.patch)

## docs: explain unsupported game_dir option (#793)

- Commit: `36f677f701b5b5ebc244572a4a8d9b04b9e5637c`
- Date: 2026-12-07T09:49:33+05:30
- Files:
  - `M	docs/troubleshooting-and-crashes.md`

Exact patch: [`36f677f701b5b5ebc244572a4a8d9b04b9e5637c.patch`](../patches/larpcity-larp/36f677f701b5b5ebc244572a4a8d9b04b9e5637c.patch)

## docs: point Windows Radeon crash reports to the AMD download (#958)

- Commit: `20698889352e1e4f2135b1c0e75768ddbcbc3c07`
- Date: 2026-12-07T09:49:38+05:30
- Files:
  - `M	README.md`
  - `M	docs/troubleshooting-and-crashes.md`

Exact patch: [`20698889352e1e4f2135b1c0e75768ddbcbc3c07.patch`](../patches/larpcity-larp/20698889352e1e4f2135b1c0e75768ddbcbc3c07.patch)

## cli: reject zero workers for offline translation (#964)

- Commit: `5e830c826c1e4a1f3013bbbb4ce89cc21fe31cd9`
- Date: 2026-12-07T09:49:43+05:30
- Files:
  - `M	apps/larp/src/main.rs`

Exact patch: [`5e830c826c1e4a1f3013bbbb4ce89cc21fe31cd9.patch`](../patches/larpcity-larp/5e830c826c1e4a1f3013bbbb4ce89cc21fe31cd9.patch)

## cli: report missing scan roots before walking input files (#965)

- Commit: `003550cd5350101de314dc07d1fbeb0ac3e749e5`
- Date: 2026-12-07T09:49:49+05:30
- Files:
  - `M	apps/larp/src/main.rs`

Exact patch: [`003550cd5350101de314dc07d1fbeb0ac3e749e5.patch`](../patches/larpcity-larp/003550cd5350101de314dc07d1fbeb0ac3e749e5.patch)

## zip-logs: declare UTF-8 filenames in ZIP headers (#972)

- Commit: `5fbac0af76a39c702686c86838ecefc93258d341`
- Date: 2026-12-07T09:49:54+05:30
- Files:
  - `M	apps/larp/src/ziplogs.rs`

Exact patch: [`5fbac0af76a39c702686c86838ecefc93258d341.patch`](../patches/larpcity-larp/5fbac0af76a39c702686c86838ecefc93258d341.patch)

## fix(gpu): LARP_SHADER_REPLACE takes its folder and off values without spaces or case (#981)

- Commit: `6091bab3613583891c2af6f960c7140ea1dbe6c5`
- Date: 2026-12-07T09:49:59+05:30
- Files:
  - `M	crates/larp-gpu/src/shader_replace.rs`

Exact patch: [`6091bab3613583891c2af6f960c7140ea1dbe6c5.patch`](../patches/larpcity-larp/6091bab3613583891c2af6f960c7140ea1dbe6c5.patch)

## fix(gameinput): melee binds X beside jump instead of being ignored (#990)

- Commit: `622993a43d86b490c97a659b4c6f0d8af5cf5d1a`
- Date: 2026-12-07T09:50:04+05:30
- Files:
  - `M	crates/larp-hle/src/modules/gameinput/mouse.rs`

Exact patch: [`622993a43d86b490c97a659b4c6f0d8af5cf5d1a.patch`](../patches/larpcity-larp/622993a43d86b490c97a659b4c6f0d8af5cf5d1a.patch)

## fix(gameinput): an input script saved with a byte order mark is read (#991)

- Commit: `cdf37782363070945db9f5284482df4e8aee303b`
- Date: 2026-12-07T09:50:09+05:30
- Files:
  - `M	crates/larp-hle/src/modules/gameinput/script.rs`

Exact patch: [`cdf37782363070945db9f5284482df4e8aee303b.patch`](../patches/larpcity-larp/cdf37782363070945db9f5284482df4e8aee303b.patch)

## tools: summarize frame timing windows and GPU coverage from existing logs (#1060)

- Commit: `b8f965658c5fe2f5e8851883f1ed161e89cc1e97`
- Date: 2026-12-07T09:50:14+05:30
- Files:
  - `A	tools/frame-report/README.md`
  - `A	tools/frame-report/frame_report.py`
  - `A	tools/frame-report/test_frame_report.py`

Exact patch: [`b8f965658c5fe2f5e8851883f1ed161e89cc1e97.patch`](../patches/larpcity-larp/b8f965658c5fe2f5e8851883f1ed161e89cc1e97.patch)

## fix(dlss): trim jitter environment value (#1270)

- Commit: `7f1a213b235004c8f06d608ffabe0426917686b5`
- Date: 2026-12-07T09:50:21+05:30
- Files:
  - `M	crates/larp-gpu/src/dlss.rs`

Exact patch: [`7f1a213b235004c8f06d608ffabe0426917686b5.patch`](../patches/larpcity-larp/7f1a213b235004c8f06d608ffabe0426917686b5.patch)

## fix(gpu): trim one-queue environment value (#1271)

- Commit: `f99f1c01dcb175cb4dd62068471268c6c391f6c3`
- Date: 2026-12-07T09:50:26+05:30
- Files:
  - `M	crates/larp-gpu/src/queues.rs`

Exact patch: [`f99f1c01dcb175cb4dd62068471268c6c391f6c3.patch`](../patches/larpcity-larp/f99f1c01dcb175cb4dd62068471268c6c391f6c3.patch)

## fix(pipeline): recover drawn pipeline history after partial writes (#1313)

- Commit: `832d1888ca17398b460116923bee6f3d5b9c6657`
- Date: 2026-12-07T09:50:31+05:30
- Files:
  - `M	crates/larp-gpu/src/pipeline/created.rs`
  - `M	crates/larp-gpu/src/pipeline/created/retry_tests.rs`
  - `M	crates/larp-gpu/src/pipeline/created/tests.rs`

Exact patch: [`832d1888ca17398b460116923bee6f3d5b9c6657.patch`](../patches/larpcity-larp/832d1888ca17398b460116923bee6f3d5b9c6657.patch)

## Log logical pipeline keys and frame numbers for sampled in-play waits (#1321)

- Commit: `c060b23cc10f764ce6cd41450685c9512c5a2004`
- Date: 2026-12-07T09:50:37+05:30
- Files:
  - `M	crates/larp-gpu/src/pipeline/make.rs`

Exact patch: [`c060b23cc10f764ce6cd41450685c9512c5a2004.patch`](../patches/larpcity-larp/c060b23cc10f764ce6cd41450685c9512c5a2004.patch)

## docs: document no-tearing override (#1397)

- Commit: `60eb7ac13185c50194057aaaf07a540826e022a6`
- Date: 2026-12-07T09:50:45+05:30
- Files:
  - `M	docs/environment-variables.md`

Exact patch: [`60eb7ac13185c50194057aaaf07a540826e022a6.patch`](../patches/larpcity-larp/60eb7ac13185c50194057aaaf07a540826e022a6.patch)

## diagnostics: mark GPU fence waits as CardWait (#1405)

- Commit: `dc162e227f93d6caf1433794841c9df103847133`
- Date: 2026-12-07T09:50:51+05:30
- Files:
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`dc162e227f93d6caf1433794841c9df103847133.patch`](../patches/larpcity-larp/dc162e227f93d6caf1433794841c9df103847133.patch)

## descriptor: raise read_record spin budget from 32 to 2048 before 1 ms sleep (#1419)

- Commit: `a9d77b8618a2d1b492d37d549361da2af53a4549`
- Date: 2026-12-07T09:50:56+05:30
- Files:
  - `M	crates/larp-gpu/src/descriptor.rs`
  - `M	crates/larp-gpu/src/descriptor/read_tests.rs`

Exact patch: [`a9d77b8618a2d1b492d37d549361da2af53a4549.patch`](../patches/larpcity-larp/a9d77b8618a2d1b492d37d549361da2af53a4549.patch)

## fix(settings): Alt+Enter keeps the display mode for the next start (#1422)

- Commit: `30b76a3f199248e8fde341e54585e7522944410e`
- Date: 2026-12-07T09:51:02+05:30
- Files:
  - `M	crates/larp-gpu/src/host.rs`
  - `M	crates/larp-gpu/src/lib.rs`
  - `M	crates/larp-hle/src/settings.rs`
  - `M	crates/larp-hle/src/settings/extra.rs`

Exact patch: [`30b76a3f199248e8fde341e54585e7522944410e.patch`](../patches/larpcity-larp/30b76a3f199248e8fde341e54585e7522944410e.patch)

## fix(gpu): keep frame telemetry from initializing D3D12 (#1440)

- Commit: `cddf5b849d514924d2f8fe4a370d451bdab969d1`
- Date: 2026-12-07T09:51:09+05:30
- Files:
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`cddf5b849d514924d2f8fe4a370d451bdab969d1.patch`](../patches/larpcity-larp/cddf5b849d514924d2f8fe4a370d451bdab969d1.patch)

## host_name: the guard's field is held for its drop; clear its warning (#1493)

- Commit: `b902c5ebaa6a039cca5ccb07a7bc26e88ba80509`
- Date: 2026-12-07T09:51:15+05:30
- Files:
  - `M	apps/larp/src/host_name.rs`

Exact patch: [`b902c5ebaa6a039cca5ccb07a7bc26e88ba80509.patch`](../patches/larpcity-larp/b902c5ebaa6a039cca5ccb07a7bc26e88ba80509.patch)

## fix(input): hide cursor in gamepad-only mode (#1538)

- Commit: `cfae6ef2a2c42900e305945d26beb6893f8d899c`
- Date: 2026-12-07T09:51:22+05:30
- Files:
  - `M	crates/larp-hle/src/modules/gameinput/mouse.rs`

Exact patch: [`cfae6ef2a2c42900e305945d26beb6893f8d899c.patch`](../patches/larpcity-larp/cfae6ef2a2c42900e305945d26beb6893f8d899c.patch)

## feat(input): LARP_MAP_MOUSE=wheel, zoom the world map with the wheel and no cursor (#1580)

- Commit: `248631e422b6862e36985f793965a5fac8f90404`
- Date: 2026-12-07T09:51:27+05:30
- Files:
  - `M	crates/larp-hle/src/mapmouse.rs`
  - `M	crates/larp-hle/src/modules/gameinput/mouse.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`248631e422b6862e36985f793965a5fac8f90404.patch`](../patches/larpcity-larp/248631e422b6862e36985f793965a5fac8f90404.patch)

## build(shaders): pass -Qstrip_debug to dxc when compiling replacement shaders (#1582)

- Commit: `641bf4d558e4d00cb644e0e26954f7135244a149`
- Date: 2026-12-07T09:51:32+05:30
- Files:
  - `M	apps/larp/build.rs`

Exact patch: [`641bf4d558e4d00cb644e0e26954f7135244a149.patch`](../patches/larpcity-larp/641bf4d558e4d00cb644e0e26954f7135244a149.patch)

## fix(gpu): distinguish shadow replacement skip reasons (#1639)

- Commit: `494231220468fd314acf7d697f49656c81dec91d`
- Date: 2026-12-07T09:51:37+05:30
- Files:
  - `M	crates/larp-gpu/src/shader_replace.rs`

Exact patch: [`494231220468fd314acf7d697f49656c81dec91d.patch`](../patches/larpcity-larp/494231220468fd314acf7d697f49656c81dec91d.patch)

## fix(larp-gpu): borderless window covers its monitor exactly under Wine (#1650)

- Commit: `1eba13b9de0f25665d2165deffb699bffbcb46ed`
- Date: 2026-12-07T09:51:42+05:30
- Files:
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`1eba13b9de0f25665d2165deffb699bffbcb46ed.patch`](../patches/larpcity-larp/1eba13b9de0f25665d2165deffb699bffbcb46ed.patch)

## fix(input/haptics): skip failing audio endpoints during DualSense scan and wake promptly on reconnect (#1651)

- Commit: `c2549c249dc9e220cba3a723b75953b5c2500824`
- Date: 2026-12-07T09:51:47+05:30
- Files:
  - `M	crates/larp-hle/src/modules/gameinput/haptics.rs`

Exact patch: [`c2549c249dc9e220cba3a723b75953b5c2500824.patch`](../patches/larpcity-larp/c2549c249dc9e220cba3a723b75953b5c2500824.patch)

## fix(dlss): LARP_UPSCALER=0 leaves the title's upscaler unhooked, as off does (#1656)

- Commit: `d9259d4489d0e773ecfc37ccab2c8ded7dcd6ffc`
- Date: 2026-12-07T09:51:52+05:30
- Files:
  - `M	apps/larp/src/run.rs`
  - `M	crates/larp-gpu/src/dlss.rs`
  - `M	crates/larp-hle/src/settings.rs`

Exact patch: [`d9259d4489d0e773ecfc37ccab2c8ded7dcd6ffc.patch`](../patches/larpcity-larp/d9259d4489d0e773ecfc37ccab2c8ded7dcd6ffc.patch)

## docs(env): LARP_PERF_OVERLAY lists the values perf.rs reads (#1668)

- Commit: `471a0c1eff2c76bacd45b3d93fc7e186b36538eb`
- Date: 2026-12-07T09:51:57+05:30
- Files:
  - `M	docs/environment-variables.md`

Exact patch: [`471a0c1eff2c76bacd45b3d93fc7e186b36538eb.patch`](../patches/larpcity-larp/471a0c1eff2c76bacd45b3d93fc7e186b36538eb.patch)

## feat(input): add dynamic and LARP_DS_LIGHTBAR RGB light bar support for DualShock 4 (#1669)

- Commit: `105be52818f2fc8129714a2fe65e586c5a740b10`
- Date: 2026-12-07T09:52:02+05:30
- Files:
  - `M	crates/larp-hle/src/modules/gameinput/playstation.rs`

Exact patch: [`105be52818f2fc8129714a2fe65e586c5a740b10.patch`](../patches/larpcity-larp/105be52818f2fc8129714a2fe65e586c5a740b10.patch)

## i18n(pl): bring Polish translations up to date and fix wording (#1673)

- Commit: `3d355dc832e157315351e213cfad738a601876e7`
- Date: 2026-12-07T09:52:08+05:30
- Files:
  - `M	locales/pl.json`

Exact patch: [`3d355dc832e157315351e213cfad738a601876e7.patch`](../patches/larpcity-larp/3d355dc832e157315351e213cfad738a601876e7.patch)

## docs(controls): DualSense triggers and light bar need the HID path, not SDL (#1704)

- Commit: `bc41aa79fde69cfb8c770ac5f378e4f5566d7cc6`
- Date: 2026-12-07T09:52:12+05:30
- Files:
  - `M	docs/controls-and-input.md`

Exact patch: [`bc41aa79fde69cfb8c770ac5f378e4f5566d7cc6.patch`](../patches/larpcity-larp/bc41aa79fde69cfb8c770ac5f378e4f5566d7cc6.patch)

## gpu: descriptor: take a released slot's kept resource before the slot reads free (#1735)

- Commit: `b3d429e12381523dc6c13c3b913a49324a52c4fc`
- Date: 2026-12-07T09:52:18+05:30
- Files:
  - `M	crates/larp-gpu/src/descriptor/host.rs`

Exact patch: [`b3d429e12381523dc6c13c3b913a49324a52c4fc.patch`](../patches/larpcity-larp/b3d429e12381523dc6c13c3b913a49324a52c4fc.patch)

## fix(hle/xasync): eliminate pending_with/GetResult UAF races and post-terminate delayed delivery (#1742)

- Commit: `0a9cc063e22c7750a5e9cd95660e731af85bbf5f`
- Date: 2026-12-07T09:52:45+05:30
- Files:
  - `M	crates/larp-hle/src/modules/xasync.rs`

Exact patch: [`0a9cc063e22c7750a5e9cd95660e731af85bbf5f.patch`](../patches/larpcity-larp/0a9cc063e22c7750a5e9cd95660e731af85bbf5f.patch)

## perf(gpu/object): lock-free empty checks, O(log N) private-data cleanup, SetName fast-path, and NAMED leak fix (#1765)

- Commit: `78e65bc031ab998207c995f6d38e1fac284d8bd9`
- Date: 2026-12-07T09:53:44+05:30
- Files:
  - `M	crates/larp-gpu/src/object.rs`

Exact patch: [`78e65bc031ab998207c995f6d38e1fac284d8bd9.patch`](../patches/larpcity-larp/78e65bc031ab998207c995f6d38e1fac284d8bd9.patch)

## test(gpu): give each blob and pipeline catalog test its own folder (#1783)

- Commit: `a062738729732fbbebb1dce69eb990613f74c2bc`
- Date: 2026-12-07T09:53:50+05:30
- Files:
  - `M	crates/larp-gpu/src/pipeline/blobs/tests.rs`
  - `M	crates/larp-gpu/src/pipeline/created/tests.rs`

Exact patch: [`a062738729732fbbebb1dce69eb990613f74c2bc.patch`](../patches/larpcity-larp/a062738729732fbbebb1dce69eb990613f74c2bc.patch)

## fix(gpu): drop per-heap caches when a descriptor heap is destroyed (#1836)

- Commit: `3b064aeb32e03a2f295b4b2b1405a2f9bd741086`
- Date: 2026-12-07T09:53:55+05:30
- Files:
  - `M	crates/larp-gpu/src/descriptor.rs`
  - `M	crates/larp-gpu/src/draw.rs`
  - `M	crates/larp-gpu/src/memory.rs`

Exact patch: [`3b064aeb32e03a2f295b4b2b1405a2f9bd741086.patch`](../patches/larpcity-larp/3b064aeb32e03a2f295b4b2b1405a2f9bd741086.patch)

## docs(launchers): document external MFGUnlocker setup and launcher env vars (#1886)

- Commit: `1c4bbf3782426a04f54087d27301d3b8c09a7d13`
- Date: 2026-12-07T09:53:59+05:30
- Files:
  - `M	docs/launchers/README.md`
  - `M	docs/setup-and-quickstart.md`

Exact patch: [`1c4bbf3782426a04f54087d27301d3b8c09a7d13.patch`](../patches/larpcity-larp/1c4bbf3782426a04f54087d27301d3b8c09a7d13.patch)

## fix(overlay): use the same slow-frame mean in both F9 panels (#1903)

- Commit: `6390a1afbeffaf491ce42e99691ec53e2e8576ec`
- Date: 2026-12-07T09:54:04+05:30
- Files:
  - `M	crates/larp-gpu/src/overlay/painted.rs`
  - `M	crates/larp-gpu/src/overlay/perf.rs`

Exact patch: [`6390a1afbeffaf491ce42e99691ec53e2e8576ec.patch`](../patches/larpcity-larp/6390a1afbeffaf491ce42e99691ec53e2e8576ec.patch)

## docs: describe the flight keys without naming commercial titles (#1972)

- Commit: `89dfa38de0561ab63eab35be887981e93200f397`
- Date: 2026-12-07T09:54:09+05:30
- Files:
  - `M	crates/larp-hle/src/modules/gameinput/mouse.rs`
  - `M	crates/larp-hle/src/vehicle.rs`
  - `M	docs/controls-and-input.md`
  - `M	docs/controls.example.ini`

Exact patch: [`89dfa38de0561ab63eab35be887981e93200f397.patch`](../patches/larpcity-larp/89dfa38de0561ab63eab35be887981e93200f397.patch)

## nv-profile: ask for an administrator prompt whenever the driver refuses a write (#695)

- Commit: `4b5b77a777cb836350cca4483f19e35f37e85ad2`
- Date: 2026-12-07T09:55:07+05:30
- Files:
  - `M	apps/larp/src/nvprofile.rs`

Exact patch: [`4b5b77a777cb836350cca4483f19e35f37e85ad2.patch`](../patches/larpcity-larp/4b5b77a777cb836350cca4483f19e35f37e85ad2.patch)

## fix(gameinput): an input script's down keeps a button held after a press (#748)

- Commit: `addb9cc3940f696821d977d35cec284f69c72c7d`
- Date: 2026-12-07T09:55:14+05:30
- Files:
  - `M	crates/larp-hle/src/modules/gameinput/script.rs`

Exact patch: [`addb9cc3940f696821d977d35cec284f69c72c7d.patch`](../patches/larpcity-larp/addb9cc3940f696821d977d35cec284f69c72c7d.patch)

## gpu: make hashed descriptor lock striping opt-in (#1064)

- Commit: `b6c013df4acdd64dfb5b6e53de307b104a9d43b5`
- Date: 2026-12-07T09:55:21+05:30
- Files:
  - `M	crates/larp-gpu/src/descriptor/host.rs`
  - `A	crates/larp-gpu/src/descriptor/host/stripes.rs`
  - `M	docs/environment-variables.md`
  - `A	tools/descriptor_locks.rs`

Exact patch: [`b6c013df4acdd64dfb5b6e53de307b104a9d43b5.patch`](../patches/larpcity-larp/b6c013df4acdd64dfb5b6e53de307b104a9d43b5.patch)

## fix(launchers): write the play log with Tee-Object -LiteralPath (#799) (#1385)

- Commit: `be26a8be0456de564fa2a9b77ce3f1942ed2c02d`
- Date: 2026-12-07T09:55:28+05:30
- Files:
  - `M	docs/launchers/3-Play-SeriesS-KBM.bat`
  - `M	docs/launchers/3-Play-SeriesX-KBM.bat`
  - `M	docs/launchers/4-Play-SeriesS-Gamepad-Xbox.bat`
  - `M	docs/launchers/4-Play-SeriesX-Gamepad-Xbox.bat`
  - `M	docs/launchers/5-Play-SeriesS-Gamepad-PS.bat`
  - `M	docs/launchers/5-Play-SeriesX-Gamepad-PS.bat`

Exact patch: [`be26a8be0456de564fa2a9b77ce3f1942ed2c02d.patch`](../patches/larpcity-larp/be26a8be0456de564fa2a9b77ce3f1942ed2c02d.patch)

## fix(launchers): read game-dir.txt as UTF-8 so non-ASCII game folders work (#1388) (#1399)

- Commit: `0faa2cce1b84be8b5f834ed476acaa4585e55370`
- Date: 2026-12-07T09:55:37+05:30
- Files:
  - `M	docs/launchers/3-Play-SeriesS-KBM.bat`
  - `M	docs/launchers/3-Play-SeriesX-KBM.bat`
  - `M	docs/launchers/4-Play-SeriesS-Gamepad-Xbox.bat`
  - `M	docs/launchers/4-Play-SeriesX-Gamepad-Xbox.bat`
  - `M	docs/launchers/5-Play-SeriesS-Gamepad-PS.bat`
  - `M	docs/launchers/5-Play-SeriesX-Gamepad-PS.bat`
  - `M	docs/launchers/README.md`

Exact patch: [`0faa2cce1b84be8b5f834ed476acaa4585e55370.patch`](../patches/larpcity-larp/0faa2cce1b84be8b5f834ed476acaa4585e55370.patch)

## fix(shader_replace): warn when the replacement folder gives no usable shader (#1426)

- Commit: `2a2078fe2ed2c3a2a4e419e0ae715732ebbbb864`
- Date: 2026-12-07T09:55:44+05:30
- Files:
  - `M	crates/larp-gpu/src/shader_replace.rs`

Exact patch: [`2a2078fe2ed2c3a2a4e419e0ae715732ebbbb864.patch`](../patches/larpcity-larp/2a2078fe2ed2c3a2a4e419e0ae715732ebbbb864.patch)

## perf(gpu): count heap span bytes only for debug logs (#1481)

- Commit: `56af558fff0aaaa00ba2ae46ff6c13260b030912`
- Date: 2026-12-07T09:55:51+05:30
- Files:
  - `M	crates/larp-gpu/src/draw.rs`

Exact patch: [`56af558fff0aaaa00ba2ae46ff6c13260b030912.patch`](../patches/larpcity-larp/56af558fff0aaaa00ba2ae46ff6c13260b030912.patch)

## fix(gpu): accept 0x-prefixed leave-out hashes (#1522)

- Commit: `eb85fe362f24b4c7379e20e68ad657e33910d0b6`
- Date: 2026-12-07T09:55:58+05:30
- Files:
  - `M	crates/larp-gpu/src/pipeline/make.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`eb85fe362f24b4c7379e20e68ad657e33910d0b6.patch`](../patches/larpcity-larp/eb85fe362f24b4c7379e20e68ad657e33910d0b6.patch)

## queue: test that suspend returns once the flights have landed (#1531)

- Commit: `73cc417597747c63e16328740db35133035fac73`
- Date: 2026-12-07T04:16:59Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`
  - `M	crates/larp-gpu/src/queue.rs`

Exact patch: [`73cc417597747c63e16328740db35133035fac73.patch`](../patches/larpcity-larp/73cc417597747c63e16328740db35133035fac73.patch)

## xmem: count the title's own memory (opt-in LARP_TITLE_MEMORY=title) (#1491)

- Commit: `de9b9cd86eb4ed750ab682f4b8d9a572b9120f92`
- Date: 2026-12-07T04:34:11Z
- Files:
  - `M	crates/larp-hle/src/modules/mod.rs`
  - `M	crates/larp-hle/src/modules/xmem.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`de9b9cd86eb4ed750ab682f4b8d9a572b9120f92.patch`](../patches/larpcity-larp/de9b9cd86eb4ed750ab682f4b8d9a572b9120f92.patch)

## fix(ziplogs): avoid overwriting diagnostic archives (#1317)

- Commit: `3d1a55a2ae1a1506277141f07142db37c74cec40`
- Date: 2026-12-07T04:34:25Z
- Files:
  - `M	apps/larp/src/ziplogs.rs`

Exact patch: [`3d1a55a2ae1a1506277141f07142db37c74cec40.patch`](../patches/larpcity-larp/3d1a55a2ae1a1506277141f07142db37c74cec40.patch)

## docs: MFG Unlocker setup with the Streamline backend (#396)

- Commit: `f9ea03c03af6f6099d0f16d01a72b0b416984465`
- Date: 2026-12-07T04:34:48Z
- Files:
  - `M	README.md`
  - `M	docs/environment-variables.md`
  - `M	docs/setup-and-quickstart.md`

Exact patch: [`f9ea03c03af6f6099d0f16d01a72b0b416984465.patch`](../patches/larpcity-larp/f9ea03c03af6f6099d0f16d01a72b0b416984465.patch)

## fix(xgamesave): a save blob that cannot be read is not lost moving the old layout (#1760)

- Commit: `71db8143536496ddd7e4249d06d64c62cbeb91d0`
- Date: 2026-12-07T05:02:27Z
- Files:
  - `M	crates/larp-hle/src/modules/xgamesave.rs`

Exact patch: [`71db8143536496ddd7e4249d06d64c62cbeb91d0.patch`](../patches/larpcity-larp/71db8143536496ddd7e4249d06d64c62cbeb91d0.patch)

## chore(tools): tools/measure/analyze.py, a redacted report of one measurement run (#1645)

- Commit: `a8d0dee9036c312f73593c58364e8878be7d8bbf`
- Date: 2026-12-07T05:02:32Z
- Files:
  - `A	tools/measure/.gitignore`
  - `A	tools/measure/ANALYZE.md`
  - `A	tools/measure/analyze.py`
  - `A	tools/measure/report.schema.json`
  - `A	tools/measure/tests/support.py`
  - `A	tools/measure/tests/test_analyze.py`

Exact patch: [`a8d0dee9036c312f73593c58364e8878be7d8bbf.patch`](../patches/larpcity-larp/a8d0dee9036c312f73593c58364e8878be7d8bbf.patch)

## perf(gpu/bufobj): lock-free per-heap bounds fast path, read-before-write releases, and zero-Arc in_one (#1537)

- Commit: `e81f3a05c64241e657baa64b210785cd05c05a86`
- Date: 2026-12-07T05:02:37Z
- Files:
  - `M	crates/larp-gpu/src/bufobj.rs`

Exact patch: [`e81f3a05c64241e657baa64b210785cd05c05a86.patch`](../patches/larpcity-larp/e81f3a05c64241e657baa64b210785cd05c05a86.patch)

## perf(gpu/regions): lock-free seqlock fast paths for owned, execute-read, and graphics-heap queries (#1526)

- Commit: `9a1190075625b60dc6505f54d2a26aec015ff590`
- Date: 2026-12-07T05:02:41Z
- Files:
  - `M	crates/larp-gpu/src/regions.rs`

Exact patch: [`9a1190075625b60dc6505f54d2a26aec015ff590.patch`](../patches/larpcity-larp/9a1190075625b60dc6505f54d2a26aec015ff590.patch)

## perf(gpu/indirect): eliminate per-thread global atomics and CAS retry loop in argument clamp shader (#1477)

- Commit: `81f6c0ec4b54f03be6aede434bf9091d1eb9a1b8`
- Date: 2026-12-07T05:02:46Z
- Files:
  - `M	crates/larp-gpu/src/indirect.rs`

Exact patch: [`81f6c0ec4b54f03be6aede434bf9091d1eb9a1b8.patch`](../patches/larpcity-larp/81f6c0ec4b54f03be6aede434bf9091d1eb9a1b8.patch)

## perf(gpu): set tiered WDDM residency priorities to prevent VRAM eviction stalls (#1450)

- Commit: `6308c71d9b34db55ca2dad1d962642defc8f30c1`
- Date: 2026-12-07T05:02:51Z
- Files:
  - `M	crates/larp-gpu/src/dlssfg.rs`
  - `M	crates/larp-gpu/src/heaps.rs`
  - `M	crates/larp-gpu/src/host.rs`
  - `M	crates/larp-gpu/src/lib.rs`
  - `M	crates/larp-gpu/src/mvfg.rs`
  - `A	crates/larp-gpu/src/residency.rs`
  - `M	crates/larp-gpu/src/resource.rs`
  - `M	crates/larp-gpu/src/sharpen.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`6308c71d9b34db55ca2dad1d962642defc8f30c1.patch`](../patches/larpcity-larp/6308c71d9b34db55ca2dad1d962642defc8f30c1.patch)

## gpu: limit root constant updates to the changed word range (#1065)

- Commit: `3bf768cff7863fce2478b0738a767fedb1b6cef0`
- Date: 2026-12-07T05:03:00Z
- Files:
  - `M	crates/larp-gpu/src/draw.rs`

Exact patch: [`3bf768cff7863fce2478b0738a767fedb1b6cef0.patch`](../patches/larpcity-larp/3bf768cff7863fce2478b0738a767fedb1b6cef0.patch)

## perf(gpu/heapfeed): coalesce contiguous copy-queue regions, stack-first outside(), and lock-free metadata (#1602)

- Commit: `73c684b9d2a597eec34c5e2d924da863d6f5fdfc`
- Date: 2026-12-07T05:06:00Z
- Files:
  - `M	crates/larp-gpu/src/heapfeed.rs`

Exact patch: [`73c684b9d2a597eec34c5e2d924da863d6f5fdfc.patch`](../patches/larpcity-larp/73c684b9d2a597eec34c5e2d924da863d6f5fdfc.patch)

## perf(gpu/finals): per-class live seqlock bounds, zero-alloc probes, and in-place interval merge (#1566)

- Commit: `0db921c3d2290d9bf2271f219830b8dc6775780f`
- Date: 2026-12-07T05:06:05Z
- Files:
  - `M	crates/larp-gpu/src/finals.rs`

Exact patch: [`0db921c3d2290d9bf2271f219830b8dc6775780f.patch`](../patches/larpcity-larp/0db921c3d2290d9bf2271f219830b8dc6775780f.patch)

## gpu: skip overlap sorting for ordered disjoint copy batches (#1066)

- Commit: `1045aa352d21f660323e81fdf12e8192e585085b`
- Date: 2026-12-07T05:06:10Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`1045aa352d21f660323e81fdf12e8192e585085b.patch`](../patches/larpcity-larp/1045aa352d21f660323e81fdf12e8192e585085b.patch)

## gpu: stream preordered copy runs without building an index vector (#1073)

- Commit: `ea831c5492974ef0b4a13cde414c85cde4308e83`
- Date: 2026-12-07T05:06:15Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`
  - `A	crates/larp-gpu/src/host/copy_stream.rs`

Exact patch: [`ea831c5492974ef0b4a13cde414c85cde4308e83.patch`](../patches/larpcity-larp/ea831c5492974ef0b4a13cde414c85cde4308e83.patch)

## fix(gpu): do not let a stale target\<target>\shader-replace win over the build output (#586)

- Commit: `9dd912db1695c0378a420047e1b6e3c6c94b8edf`
- Date: 2026-12-07T05:34:09Z
- Files:
  - `M	crates/larp-gpu/src/shader_replace.rs`

Exact patch: [`9dd912db1695c0378a420047e1b6e3c6c94b8edf.patch`](../patches/larpcity-larp/9dd912db1695c0378a420047e1b6e3c6c94b8edf.patch)

## perf(gpu): signal copy fence immediately after submission uploads to overlap with prep (#1161)

- Commit: `040205745bba4723a74d7e0bb5143d279289551b`
- Date: 2026-12-07T05:34:14Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`040205745bba4723a74d7e0bb5143d279289551b.patch`](../patches/larpcity-larp/040205745bba4723a74d7e0bb5143d279289551b.patch)

## perf(gpu): look up a mapped view's aliases in one pass (#1926)

- Commit: `b217c7ea49904c8276462744cac09a6ebeb40ef4`
- Date: 2026-12-07T05:34:19Z
- Files:
  - `M	crates/larp-gpu/src/titleviews.rs`
  - `M	crates/larp-gpu/src/watch.rs`

Exact patch: [`b217c7ea49904c8276462744cac09a6ebeb40ef4.patch`](../patches/larpcity-larp/b217c7ea49904c8276462744cac09a6ebeb40ef4.patch)

## core: a shared reader for word-valued environment variables (#2017)

- Commit: `174ff250b7df4ad1846eb62ded4ff7bbcf1962c2`
- Date: 2026-12-07T05:38:55Z
- Files:
  - `M	apps/larp/src/run.rs`
  - `M	crates/larp-core/src/switch.rs`
  - `M	crates/larp-gpu/src/dlss.rs`
  - `M	crates/larp-gpu/src/slfg.rs`
  - `M	crates/larp-hle/src/modules/bink.rs`
  - `M	crates/larp-hle/src/modules/gameinput/playstation.rs`
  - `M	crates/larp-hle/src/modules/placement.rs`

Exact patch: [`174ff250b7df4ad1846eb62ded4ff7bbcf1962c2.patch`](../patches/larpcity-larp/174ff250b7df4ad1846eb62ded4ff7bbcf1962c2.patch)

## settings: live DualSense light bar & USB haptics controls in F10 menu (#1326)

- Commit: `32fbe2337b0f6b6f961e564202185f309fe9b5b8`
- Date: 2026-12-07T05:40:05Z
- Files:
  - `M	apps/larp/src/run.rs`
  - `M	crates/larp-hle/src/modules/gameinput.rs`
  - `M	crates/larp-hle/src/modules/gameinput/haptics.rs`
  - `M	crates/larp-hle/src/modules/gameinput/playstation.rs`
  - `M	crates/larp-hle/src/settings/extra.rs`
  - `M	crates/larp-hle/src/settings/look.rs`
  - `M	crates/larp-hle/src/settings/share.rs`
  - `M	docs/controls-and-input.md`
  - `M	docs/environment-variables.md`
  - `M	locales/de.json`
  - `M	locales/en.json`
  - `M	locales/es.json`
  - `M	locales/fr.json`
  - `M	locales/pl.json`
  - `M	locales/pt-BR.json`
  - `M	locales/ru.json`
  - `M	locales/tr.json`
  - `M	locales/zh-CN.json`
  - `M	locales/zh-TW.json`

Exact patch: [`32fbe2337b0f6b6f961e564202185f309fe9b5b8.patch`](../patches/larpcity-larp/32fbe2337b0f6b6f961e564202185f309fe9b5b8.patch)

## feat(gpu): opt-in keep of world-load pipelines (LARP_KEEP_WORLD_LOAD) (#967)

- Commit: `e18ef2aad07d49eb00deb358cec4b8308bab9d1d`
- Date: 2026-12-07T05:40:07Z
- Files:
  - `M	apps/larp/src/hooks.rs`
  - `M	crates/larp-gpu/src/pipeline.rs`
  - `M	crates/larp-gpu/src/pipeline/make.rs`
  - `M	crates/larp-hle/src/modules/d3d12x.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`e18ef2aad07d49eb00deb358cec4b8308bab9d1d.patch`](../patches/larpcity-larp/e18ef2aad07d49eb00deb358cec4b8308bab9d1d.patch)

## fix(pipeline): read LARP_KEEP_GRAPHICS_PIPELINES trimmed and warn on other values (#1932)

- Commit: `54f922ca08ebd95236eb2e20efbadf01b2bf2890`
- Date: 2026-12-07T05:40:12Z
- Files:
  - `M	apps/larp/src/run.rs`

Exact patch: [`54f922ca08ebd95236eb2e20efbadf01b2bf2890.patch`](../patches/larpcity-larp/54f922ca08ebd95236eb2e20efbadf01b2bf2890.patch)

## fix(input,settings): prevent F10 close from wedging input on drift/held keys (#1254) (#1315)

- Commit: `2cf1ff75b330ba792a35f09c30ea6dc6e7bfd227`
- Date: 2026-12-07T06:10:48Z
- Files:
  - `M	crates/larp-hle/src/modules/gameinput.rs`
  - `M	crates/larp-hle/src/modules/gameinput/mouse.rs`
  - `M	crates/larp-hle/src/settings.rs`
  - `M	crates/larp-hle/src/settings/menu.rs`

Exact patch: [`2cf1ff75b330ba792a35f09c30ea6dc6e7bfd227.patch`](../patches/larpcity-larp/2cf1ff75b330ba792a35f09c30ea6dc6e7bfd227.patch)

## perf(gpu/pipeline): zero-copy catalog parsing and shared GraphicsState with cached describe() (#1997)

- Commit: `111bb0dabfef52382c46c88ff49e782915844718`
- Date: 2026-12-07T06:20:33Z
- Files:
  - `M	crates/larp-gpu/src/pipeline.rs`
  - `M	crates/larp-gpu/src/pipeline/created.rs`
  - `M	crates/larp-gpu/src/pipeline/created/retry_tests.rs`
  - `M	crates/larp-gpu/src/pipeline/created/tests.rs`
  - `M	crates/larp-gpu/src/pipeline/host.rs`
  - `M	crates/larp-gpu/src/pipeline/make.rs`

Exact patch: [`111bb0dabfef52382c46c88ff49e782915844718.patch`](../patches/larpcity-larp/111bb0dabfef52382c46c88ff49e782915844718.patch)

## fix(gpu/pipeline): treat passed-over rectangle fallback as skipped, not refused (#2066)

- Commit: `0a1635a746cadb8a1ea15ed93be82703ea229801`
- Date: 2026-12-07T06:46:36Z
- Files:
  - `M	crates/larp-gpu/src/pipeline/host.rs`
  - `A	crates/larp-gpu/src/pipeline/host/tests.rs`

Exact patch: [`0a1635a746cadb8a1ea15ed93be82703ea229801.patch`](../patches/larpcity-larp/0a1635a746cadb8a1ea15ed93be82703ea229801.patch)

## card times: frame generation's own lists (#1137)

- Commit: `7c0dde28cef3d5c65fcb5492c26cb8ea84fa7b6a`
- Date: 2026-12-07T07:31:18Z
- Files:
  - `M	crates/larp-gpu/src/cardzones.rs`
  - `M	crates/larp-gpu/src/dlssfg.rs`

Exact patch: [`7c0dde28cef3d5c65fcb5492c26cb8ea84fa7b6a.patch`](../patches/larpcity-larp/7c0dde28cef3d5c65fcb5492c26cb8ea84fa7b6a.patch)

## test(gpu): run places_are_the_lists on native Windows NVIDIA only (#2047)

- Commit: `3c6e3f70d54cf6ef42f1e04a7a2e50aa310b7b3d`
- Date: 2026-12-07T07:33:28Z
- Files:
  - `M	crates/larp-gpu/src/pipeline/samplers.rs`

Exact patch: [`3c6e3f70d54cf6ef42f1e04a7a2e50aa310b7b3d.patch`](../patches/larpcity-larp/3c6e3f70d54cf6ef42f1e04a7a2e50aa310b7b3d.patch)

## feat(input,settings): add live PS5-style DualSense trigger intensity (Strong/Medium/Weak/Off) (#1672)

- Commit: `018661f509a2e36ab9c48fa058a5b6f511e5bbcd`
- Date: 2026-12-07T07:36:40Z
- Files:
  - `M	apps/larp/src/run.rs`
  - `M	crates/larp-hle/src/modules/gameinput.rs`
  - `M	crates/larp-hle/src/modules/gameinput/playstation.rs`
  - `M	crates/larp-hle/src/modules/gameinput/ps5_trigger.rs`
  - `M	crates/larp-hle/src/settings/extra.rs`
  - `M	crates/larp-hle/src/settings/look.rs`
  - `M	crates/larp-hle/src/settings/share.rs`
  - `M	docs/controls-and-input.md`
  - `M	docs/environment-variables.md`
  - `M	locales/de.json`
  - `M	locales/en.json`
  - `M	locales/es.json`
  - `M	locales/fr.json`
  - `M	locales/pl.json`
  - `M	locales/pt-BR.json`
  - `M	locales/ru.json`
  - `M	locales/tr.json`
  - `M	locales/zh-CN.json`
  - `M	locales/zh-TW.json`

Exact patch: [`018661f509a2e36ab9c48fa058a5b6f511e5bbcd.patch`](../patches/larpcity-larp/018661f509a2e36ab9c48fa058a5b6f511e5bbcd.patch)

## fix(gpu): keep debug frame telemetry from initializing D3D12 (#2013)

- Commit: `5eb9796ab66e2b3ec6083ef23da3a6822d45df5b`
- Date: 2026-12-07T08:14:01Z
- Files:
  - `M	crates/larp-gpu/src/cardmem.rs`
  - `M	crates/larp-gpu/src/cardzones.rs`
  - `M	crates/larp-gpu/src/copystat.rs`
  - `M	crates/larp-gpu/src/host.rs`
  - `M	crates/larp-gpu/src/hostmem.rs`

Exact patch: [`5eb9796ab66e2b3ec6083ef23da3a6822d45df5b.patch`](../patches/larpcity-larp/5eb9796ab66e2b3ec6083ef23da3a6822d45df5b.patch)

## gpu: read LARP_D3D12_DRED=0 and five more set-means-on switches as off (#1441)

- Commit: `a8b35269511545e1cfb995ce27533b3d7aef5fe5`
- Date: 2026-12-07T08:26:13Z
- Files:
  - `M	crates/larp-gpu/src/capture.rs`
  - `M	crates/larp-gpu/src/host.rs`
  - `M	crates/larp-gpu/src/pix.rs`
  - `M	crates/larp-gpu/src/sparse.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`a8b35269511545e1cfb995ce27533b3d7aef5fe5.patch`](../patches/larpcity-larp/a8b35269511545e1cfb995ce27533b3d7aef5fe5.patch)

## fix(gpu): stop on a GPU without DXR, warn at tier 1.0 (#1720) (#1830)

- Commit: `6f89c27a9a0b2064f23e5d651bc8c972e2eca290`
- Date: 2026-12-07T08:31:51Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`
  - `M	crates/larp-gpu/src/rt.rs`
  - `M	docs/environment-variables.md`
  - `M	docs/faq.md`
  - `M	docs/troubleshooting-and-crashes.md`

Exact patch: [`6f89c27a9a0b2064f23e5d651bc8c972e2eca290.patch`](../patches/larpcity-larp/6f89c27a9a0b2064f23e5d651bc8c972e2eca290.patch)

## perf(dsp): 1024-pt safe scalar real-FFT convolution in chad.dll (#1824)

- Commit: `63b25ff0ec0616cafb2a035b26405562a6c1ed4f`
- Date: 2026-12-07T08:31:55Z
- Files:
  - `M	crates/larp-hle/src/modules/dsp.rs`
  - `A	crates/larp-hle/src/modules/dsp/convolution.rs`
  - `A	crates/larp-hle/src/modules/dsp/fft.rs`

Exact patch: [`63b25ff0ec0616cafb2a035b26405562a6c1ed4f.patch`](../patches/larpcity-larp/63b25ff0ec0616cafb2a035b26405562a6c1ed4f.patch)

## feat(gpu): opt-in quad mask variant prewarm (LARP_QUAD_PREWARM) (#970)

- Commit: `19d6bdbcf5aadbbb9525e0205b79e154f6947b61`
- Date: 2026-12-07T08:33:29Z
- Files:
  - `M	crates/larp-gpu/src/pipeline/host.rs`
  - `M	crates/larp-gpu/src/pipeline/make.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`19d6bdbcf5aadbbb9525e0205b79e154f6947b61.patch`](../patches/larpcity-larp/19d6bdbcf5aadbbb9525e0205b79e154f6947b61.patch)

## perf(gpu/rt): scan instance tables with sorted cursor (#2167)

- Commit: `d30dae38b128e4db6eca88af7ffeb300f1513630`
- Date: 2026-12-07T08:47:17Z
- Files:
  - `M	crates/larp-gpu/src/rt.rs`

Exact patch: [`d30dae38b128e4db6eca88af7ffeb300f1513630.patch`](../patches/larpcity-larp/d30dae38b128e4db6eca88af7ffeb300f1513630.patch)

## perf(gpu): reuse HUD scissor buffer (#2166)

- Commit: `d4e012ab58a32daa0affcc1708e2ba9441d6ddbd`
- Date: 2026-12-07T08:47:21Z
- Files:
  - `M	crates/larp-gpu/src/draw.rs`

Exact patch: [`d4e012ab58a32daa0affcc1708e2ba9441d6ddbd.patch`](../patches/larpcity-larp/d4e012ab58a32daa0affcc1708e2ba9441d6ddbd.patch)

## perf(gpu): retain closed query vector capacity (#2159)

- Commit: `13e71fe84009bd3fe9a8832f9b9776dd4b3195c4`
- Date: 2026-12-07T08:47:24Z
- Files:
  - `M	crates/larp-gpu/src/query.rs`

Exact patch: [`13e71fe84009bd3fe9a8832f9b9776dd4b3195c4.patch`](../patches/larpcity-larp/13e71fe84009bd3fe9a8832f9b9776dd4b3195c4.patch)

## perf(gpu): retain command allocator list capacity (#2158)

- Commit: `09f9439590009464a3c537d03f5f523364d00abb`
- Date: 2026-12-07T08:47:27Z
- Files:
  - `M	crates/larp-gpu/src/allocators.rs`

Exact patch: [`09f9439590009464a3c537d03f5f523364d00abb.patch`](../patches/larpcity-larp/09f9439590009464a3c537d03f5f523364d00abb.patch)

## perf(input): reuse PlayStation pad state buffer (#2152)

- Commit: `ba76d6f5834b5d01223cb3c6229a29cc643077a3`
- Date: 2026-12-07T08:47:31Z
- Files:
  - `M	crates/larp-hle/src/modules/gameinput.rs`
  - `M	crates/larp-hle/src/modules/gameinput/playstation.rs`

Exact patch: [`ba76d6f5834b5d01223cb3c6229a29cc643077a3.patch`](../patches/larpcity-larp/ba76d6f5834b5d01223cb3c6229a29cc643077a3.patch)

## perf(input): avoid temporary vectors when polling keyboard (#2151)

- Commit: `56e98078542361fdad6ad720027d1f2ce35d0be1`
- Date: 2026-12-07T08:47:34Z
- Files:
  - `M	crates/larp-hle/src/modules/gameinput.rs`

Exact patch: [`56e98078542361fdad6ad720027d1f2ce35d0be1.patch`](../patches/larpcity-larp/56e98078542361fdad6ad720027d1f2ce35d0be1.patch)

## fix(gpu/fence): block on ID3D12Fence::SetEventOnCompletion(NULL) (#2201) (#2215)

- Commit: `1a285779067b182b4b155840e0353e1409c2f390`
- Date: 2026-12-07T08:53:28Z
- Files:
  - `M	crates/larp-gpu/src/fence.rs`

Exact patch: [`1a285779067b182b4b155840e0353e1409c2f390.patch`](../patches/larpcity-larp/1a285779067b182b4b155840e0353e1409c2f390.patch)

## perf(shader): cut translation thread-seconds by 27% (wave32) and 34% (wave64) with bit-exact hot-path fixes (#2233)

- Commit: `dc8fb7bd8181ce2e423822327d975658b69e911e`
- Date: 2026-12-07T09:07:52Z
- Files:
  - `M	crates/larp-shader/src/emit/halves.rs`
  - `M	crates/larp-shader/src/emit/lower.rs`
  - `M	crates/larp-shader/src/emit/mod.rs`
  - `M	crates/larp-shader/src/structure.rs`
  - `A	crates/larp-shader/tests/sources.rs`

Exact patch: [`dc8fb7bd8181ce2e423822327d975658b69e911e.patch`](../patches/larpcity-larp/dc8fb7bd8181ce2e423822327d975658b69e911e.patch)

## fix(hle/dstorage): notify mips::landed(false) when dropping unrun mip reads (#2231)

- Commit: `21c1c03eba13fa2514150ebb7df4517da8ee613c`
- Date: 2026-12-07T09:10:21Z
- Files:
  - `M	crates/larp-hle/src/modules/dstorage.rs`

Exact patch: [`21c1c03eba13fa2514150ebb7df4517da8ee613c.patch`](../patches/larpcity-larp/21c1c03eba13fa2514150ebb7df4517da8ee613c.patch)

## fix(hle/xasync): track per-queue work and honor XTaskQueueTerminate wait (#2194) (#2217)

- Commit: `0d5e92c06a7fc1be570585f40814d51d4bb549f2`
- Date: 2026-12-07T09:20:15Z
- Files:
  - `M	crates/larp-hle/src/modules/xasync.rs`

Exact patch: [`0d5e92c06a7fc1be570585f40814d51d4bb549f2.patch`](../patches/larpcity-larp/0d5e92c06a7fc1be570585f40814d51d4bb549f2.patch)

## gpu: read LARP_GPU_TIMING=0 as off, so it leaves late submission on (#1442)

- Commit: `17ded0064dbada860b19ea109546745100a0a7b8`
- Date: 2026-12-07T09:53:30Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`17ded0064dbada860b19ea109546745100a0a7b8.patch`](../patches/larpcity-larp/17ded0064dbada860b19ea109546745100a0a7b8.patch)

## feat(gpu): decode Xbox PIX events and wire list/queue marker slots (#1675)

- Commit: `7203a1e6826aeaabb89862373c99a7a91a3c3ab0`
- Date: 2026-12-07T10:04:32Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`
  - `M	crates/larp-gpu/src/list.rs`
  - `D	crates/larp-gpu/src/pix.rs`
  - `A	crates/larp-gpu/src/pix/events.rs`
  - `A	crates/larp-gpu/src/pix/format.rs`
  - `A	crates/larp-gpu/src/pix/mod.rs`
  - `A	crates/larp-gpu/src/pix/wire.rs`
  - `M	crates/larp-gpu/src/queue.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`7203a1e6826aeaabb89862373c99a7a91a3c3ab0.patch`](../patches/larpcity-larp/7203a1e6826aeaabb89862373c99a7a91a3c3ab0.patch)

## test(gpu): make meter interval boundaries deterministic (#2249)

- Commit: `801d1e98ad4a1153c688f7cec273de138ea8c771`
- Date: 2026-12-07T10:10:13Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`801d1e98ad4a1153c688f7cec273de138ea8c771.patch`](../patches/larpcity-larp/801d1e98ad4a1153c688f7cec273de138ea8c771.patch)

## fix(loader): guard crash exception metadata (#2213)

- Commit: `dee0d4fda83f420c05173dff2f5622b79af451b1`
- Date: 2026-12-07T10:10:16Z
- Files:
  - `M	crates/larp-loader/src/crash.rs`

Exact patch: [`dee0d4fda83f420c05173dff2f5622b79af451b1.patch`](../patches/larpcity-larp/dee0d4fda83f420c05173dff2f5622b79af451b1.patch)

## fix(gpu): saturate sparse buffer range arithmetic (#2197)

- Commit: `555f453167d550a2a0eeac8b683fda6920b2c91f`
- Date: 2026-12-07T10:10:19Z
- Files:
  - `M	crates/larp-gpu/src/sparse.rs`

Exact patch: [`555f453167d550a2a0eeac8b683fda6920b2c91f.patch`](../patches/larpcity-larp/555f453167d550a2a0eeac8b683fda6920b2c91f.patch)

## fix(app): use checked arithmetic in exported_sdk_version's section RVA mapping (#2133)

- Commit: `f30f2214b82c58a73adf02ed51f5defe4f6fdbe1`
- Date: 2026-12-07T10:10:30Z
- Files:
  - `M	apps/larp/src/agility.rs`

Exact patch: [`f30f2214b82c58a73adf02ed51f5defe4f6fdbe1.patch`](../patches/larpcity-larp/f30f2214b82c58a73adf02ed51f5defe4f6fdbe1.patch)

## Keep quad pipeline keys separate after an interrupted append (supersedes #575) (#2074)

- Commit: `1ca23ee5aaa29e4457ab4833126a3a1ee4b8b8f7`
- Date: 2026-12-07T10:10:33Z
- Files:
  - `M	crates/larp-gpu/src/pipeline/created.rs`
  - `M	crates/larp-gpu/src/pipeline/created/retry_tests.rs`

Exact patch: [`1ca23ee5aaa29e4457ab4833126a3a1ee4b8b8f7.patch`](../patches/larpcity-larp/1ca23ee5aaa29e4457ab4833126a3a1ee4b8b8f7.patch)

## zip-logs: preserve both copies of same-named logs (supersedes #974) (#2050)

- Commit: `3edf512232342d660ed9894c70052b8c57a04b23`
- Date: 2026-12-07T10:10:41Z
- Files:
  - `M	apps/larp/src/ziplogs.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`3edf512232342d660ed9894c70052b8c57a04b23.patch`](../patches/larpcity-larp/3edf512232342d660ed9894c70052b8c57a04b23.patch)

## cli: reject contradictory nv-profile removal arguments (supersedes #963) (#2048)

- Commit: `ed6faf18d46548534b3cba8ec3c8fdfbc5a8f8e1`
- Date: 2026-12-07T10:10:44Z
- Files:
  - `M	apps/larp/src/main.rs`

Exact patch: [`ed6faf18d46548534b3cba8ec3c8fdfbc5a8f8e1.patch`](../patches/larpcity-larp/ed6faf18d46548534b3cba8ec3c8fdfbc5a8f8e1.patch)

## fix(host): the logged fps line is of every second since the last, not the last one alone (#2039)

- Commit: `399096496474f22781c0774729ada2a82031f922`
- Date: 2026-12-07T10:10:48Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`399096496474f22781c0774729ada2a82031f922.patch`](../patches/larpcity-larp/399096496474f22781c0774729ada2a82031f922.patch)

## diagnostics(audio): log unprocessed flowgraph IDs (#2078)

- Commit: `f36f3702038b286a8985ce253137e2a4f9e88d3b`
- Date: 2026-12-07T10:10:51Z
- Files:
  - `M	crates/larp-hle/src/modules/audio.rs`

Exact patch: [`f36f3702038b286a8985ce253137e2a4f9e88d3b.patch`](../patches/larpcity-larp/f36f3702038b286a8985ce253137e2a4f9e88d3b.patch)

## docs: explain shared-key action collisions (#449) (supersedes #501) (#2065)

- Commit: `605954d4b9806601915a88c0eab4cffd0aed2545`
- Date: 2026-12-07T10:10:55Z
- Files:
  - `M	docs/faq.md`

Exact patch: [`605954d4b9806601915a88c0eab4cffd0aed2545.patch`](../patches/larpcity-larp/605954d4b9806601915a88c0eab4cffd0aed2545.patch)

## docs: clarify the active save data directory (supersedes #478) (#1958)

- Commit: `a906b66964d4daf2c626345438d59909f859396c`
- Date: 2026-12-07T10:10:59Z
- Files:
  - `M	docs/faq.md`
  - `M	docs/setup-and-quickstart.md`

Exact patch: [`a906b66964d4daf2c626345438d59909f859396c.patch`](../patches/larpcity-larp/a906b66964d4daf2c626345438d59909f859396c.patch)

## settings: name the texture distance keys after their menu labels (#2309)

- Commit: `d1c9460151f9f11906289873156657f3a651cf90`
- Date: 2026-12-07T10:14:23Z
- Files:
  - `M	crates/larp-game/src/settings.rs`
  - `M	crates/larp-hle/src/settings/file.rs`
  - `M	crates/larp-hle/src/settings/look.rs`
  - `M	crates/larp-hle/src/settings/share.rs`
  - `M	locales/de.json`
  - `M	locales/en.json`
  - `M	locales/es.json`
  - `M	locales/fr.json`
  - `M	locales/pl.json`
  - `M	locales/pt-BR.json`
  - `M	locales/ru.json`
  - `M	locales/tr.json`
  - `M	locales/zh-CN.json`
  - `M	locales/zh-TW.json`

Exact patch: [`d1c9460151f9f11906289873156657f3a651cf90.patch`](../patches/larpcity-larp/d1c9460151f9f11906289873156657f3a651cf90.patch)

## chore(hle/gameinput): scope test-only playstation::pads helper to tests (#2291)

- Commit: `d6cb1c657949974af9e76c7d4538cf44d41bd4b4`
- Date: 2026-12-07T10:21:08Z
- Files:
  - `M	crates/larp-hle/src/modules/gameinput/playstation.rs`

Exact patch: [`d6cb1c657949974af9e76c7d4538cf44d41bd4b4.patch`](../patches/larpcity-larp/d6cb1c657949974af9e76c7d4538cf44d41bd4b4.patch)

## fix(loader/vehicle_notch): install call-site hook via detour::call_site (#2304)

- Commit: `304794af4ca17cee0c34324113954aec8f620828`
- Date: 2026-12-07T10:21:10Z
- Files:
  - `M	crates/larp-loader/src/vehicle_notch.rs`

Exact patch: [`304794af4ca17cee0c34324113954aec8f620828.patch`](../patches/larpcity-larp/304794af4ca17cee0c34324113954aec8f620828.patch)

## fix(hle/xasync): eliminate XAsyncGetStatus(wait=true) TOCTOU race in complete_call (#2287)

- Commit: `87e3ce90aac62cb9198c3c36441c8e66d8aab754`
- Date: 2026-12-07T10:31:04Z
- Files:
  - `M	crates/larp-hle/src/modules/xasync.rs`

Exact patch: [`87e3ce90aac62cb9198c3c36441c8e66d8aab754.patch`](../patches/larpcity-larp/87e3ce90aac62cb9198c3c36441c8e66d8aab754.patch)

## fix(loader/detour): validate target protection before mutating original or relay slot (#2302)

- Commit: `a727d7010d4ad62c19351580082fcbb55dcc7613`
- Date: 2026-12-07T10:41:05Z
- Files:
  - `M	crates/larp-loader/src/detour.rs`

Exact patch: [`a727d7010d4ad62c19351580082fcbb55dcc7613.patch`](../patches/larpcity-larp/a727d7010d4ad62c19351580082fcbb55dcc7613.patch)

## settings: a key still held when the dialog wait times out does not fire as a press (#2339)

- Commit: `bcbd0f148affd400e1861f1c1725de2a281c591a`
- Date: 2026-12-07T11:19:08Z
- Files:
  - `M	crates/larp-hle/src/settings/menu.rs`

Exact patch: [`bcbd0f148affd400e1861f1c1725de2a281c591a.patch`](../patches/larpcity-larp/bcbd0f148affd400e1861f1c1725de2a281c591a.patch)

## perf(formats/texture): macro-tile cache-line coalesced detile/tile and static swizzle LUTs (#1716)

- Commit: `bc0ba8de6e0ee5f3995b715de5ebd3d7afca0a3b`
- Date: 2026-12-07T12:02:18Z
- Files:
  - `M	crates/larp-formats/src/texture.rs`
  - `A	crates/larp-formats/tests/detile_bench.rs`

Exact patch: [`bc0ba8de6e0ee5f3995b715de5ebd3d7afca0a3b.patch`](../patches/larpcity-larp/bc0ba8de6e0ee5f3995b715de5ebd3d7afca0a3b.patch)

## perf(xmem): join placeholders without splitting an end known to be one (#2392)

- Commit: `6e5e67854f600d4c2bf67c6790b7f786eb1a04e1`
- Date: 2026-12-07T12:10:58Z
- Files:
  - `M	crates/larp-hle/src/modules/xmem.rs`

Exact patch: [`6e5e67854f600d4c2bf67c6790b7f786eb1a04e1.patch`](../patches/larpcity-larp/6e5e67854f600d4c2bf67c6790b7f786eb1a04e1.patch)

## perf(gpu): place small GPU-owned host copies in shared heaps (#1717)

- Commit: `45ea36cae6de9f1a48c7ef7fcd24aec7562e458e`
- Date: 2026-12-07T12:11:24Z
- Files:
  - `M	crates/larp-gpu/src/lib.rs`
  - `A	crates/larp-gpu/src/ownedslab.rs`
  - `M	crates/larp-gpu/src/shadow.rs`

Exact patch: [`45ea36cae6de9f1a48c7ef7fcd24aec7562e458e.patch`](../patches/larpcity-larp/45ea36cae6de9f1a48c7ef7fcd24aec7562e458e.patch)

## input: make Classic PC the default controls profile (#2471)

- Commit: `b2891e7f486e98c83f87d0764d2471d9fb5aee13`
- Date: 2026-12-07T12:25:17Z
- Files:
  - `M	crates/larp-hle/src/modules/gameinput/mouse.rs`
  - `M	crates/larp-hle/src/settings/menu.rs`
  - `M	docs/controls-and-input.md`
  - `M	docs/controls.example.ini`
  - `M	docs/environment-variables.md`

Exact patch: [`b2891e7f486e98c83f87d0764d2471d9fb5aee13.patch`](../patches/larpcity-larp/b2891e7f486e98c83f87d0764d2471d9fb5aee13.patch)

## chore(security): lock scripts and .cargo to admin in CODEOWNERS and add CI Trojan-Source/dropper guard (#2495)

- Commit: `b12e587248976a74796b1da44f51531ed0a934e5`
- Date: 2026-12-07T18:06:37+05:30
- Files:
  - `M	.github/CODEOWNERS`
  - `M	.github/workflows/ci.yml`

Exact patch: [`b12e587248976a74796b1da44f51531ed0a934e5.patch`](../patches/larpcity-larp/b12e587248976a74796b1da44f51531ed0a934e5.patch)

## chore(security): add automated anti-malware issue/comment dropper guard workflow (#2502)

- Commit: `2d5e37d018135ee2ffdcc78c7a6d57ae4f1f7a29`
- Date: 2026-12-07T18:11:28+05:30
- Files:
  - `A	.github/workflows/anti-malware-comments.yml`

Exact patch: [`2d5e37d018135ee2ffdcc78c7a6d57ae4f1f7a29.patch`](../patches/larpcity-larp/2d5e37d018135ee2ffdcc78c7a6d57ae4f1f7a29.patch)

## chore(security): gate PR larp.exe artifacts to trusted authors, run hygiene before cargo, and guard PR review comments (#2503)

- Commit: `76b227c38b4a0657d22854a90f35ffc392cada54`
- Date: 2026-12-07T18:13:44+05:30
- Files:
  - `M	.github/workflows/anti-malware-comments.yml`
  - `M	.github/workflows/ci.yml`

Exact patch: [`76b227c38b4a0657d22854a90f35ffc392cada54.patch`](../patches/larpcity-larp/76b227c38b4a0657d22854a90f35ffc392cada54.patch)

## docs(governance): add Should-This-Land gate, 8 project goals, non-goals, review verdicts, and RC soak policy (#2517)

- Commit: `b423d5b9f991e92baef2728549c577f5601f3640`
- Date: 2026-12-07T18:24:33+05:30
- Files:
  - `M	.github/PULL_REQUEST_TEMPLATE.md`
  - `M	AGENTS.md`

Exact patch: [`b423d5b9f991e92baef2728549c577f5601f3640.patch`](../patches/larpcity-larp/b423d5b9f991e92baef2728549c577f5601f3640.patch)

## chore(ci): add API-only Related PR Grouper workflow for AGENTS.md review groups (#2521)

- Commit: `3d5121c704a374a692368ade0f6f720d5026e4d1`
- Date: 2026-12-07T18:28:44+05:30
- Files:
  - `A	.github/workflows/pr-group-related.yml`

Exact patch: [`3d5121c704a374a692368ade0f6f720d5026e4d1.patch`](../patches/larpcity-larp/3d5121c704a374a692368ade0f6f720d5026e4d1.patch)

## test(gpu): run the meter tests alone in a process, with the host made before capture (#1801)

- Commit: `f781c7a41d4fe918dd4f173a5619f9048cd76458`
- Date: 2026-12-07T12:28:50Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`f781c7a41d4fe918dd4f173a5619f9048cd76458.patch`](../patches/larpcity-larp/f781c7a41d4fe918dd4f173a5619f9048cd76458.patch)

## perf(app): use mimalloc global allocator composed with diagnostics Counting (#2100)

- Commit: `feb3edc1ba597e7a7732befa144f31868cd24262`
- Date: 2026-12-07T12:32:40Z
- Files:
  - `M	Cargo.lock`
  - `M	Cargo.toml`
  - `M	apps/larp/Cargo.toml`
  - `M	apps/larp/src/main.rs`
  - `M	crates/larp-gpu/src/copystat.rs`
  - `M	crates/larp-gpu/src/lib.rs`

Exact patch: [`feb3edc1ba597e7a7732befa144f31868cd24262.patch`](../patches/larpcity-larp/feb3edc1ba597e7a7732befa144f31868cd24262.patch)

## fix(hle/gameinput): map SDL_GAMEPAD_BUTTON_TOUCHPAD to VIEW (#2485)

- Commit: `f4223d75d3bcf6e19020a5513b7e7c19afd95557`
- Date: 2026-12-07T12:39:01Z
- Files:
  - `M	crates/larp-hle/src/modules/gameinput/sdl.rs`

Exact patch: [`f4223d75d3bcf6e19020a5513b7e7c19afd95557.patch`](../patches/larpcity-larp/f4223d75d3bcf6e19020a5513b7e7c19afd95557.patch)

## feat(hle/gameinput): add DualSense and DualShock 4 capacitive touchpad support (#2490)

- Commit: `d25616033121faf58fd54b93ff9f5c98c3fa8971`
- Date: 2026-12-07T12:59:33Z
- Files:
  - `M	crates/larp-hle/src/mapmouse.rs`
  - `M	crates/larp-hle/src/modules/gameinput.rs`
  - `M	crates/larp-hle/src/modules/gameinput/playstation.rs`
  - `A	crates/larp-hle/src/modules/gameinput/touchpad.rs`
  - `M	docs/controls-and-input.md`
  - `M	docs/environment-variables.md`

Exact patch: [`d25616033121faf58fd54b93ff9f5c98c3fa8971.patch`](../patches/larpcity-larp/d25616033121faf58fd54b93ff9f5c98c3fa8971.patch)

## ci(pr-groups): group related open PRs from tools/, run the grouper after CI (#2534)

- Commit: `54c5a3de1be8bd8ff9399e6b21709ff879048694`
- Date: 2026-12-07T13:24:17Z
- Files:
  - `M	.github/workflows/pr-group-related.yml`
  - `A	tools/pr-groups/README.md`
  - `A	tools/pr-groups/pr_groups.py`
  - `A	tools/pr-groups/test_pr_groups.py`

Exact patch: [`54c5a3de1be8bd8ff9399e6b21709ff879048694.patch`](../patches/larpcity-larp/54c5a3de1be8bd8ff9399e6b21709ff879048694.patch)

## perf(gpu/pipeline): warm manifest, seeded catalog index, cached root signatures, and worker boosts (#2007)

- Commit: `ecbd66eb0b5a7c6684629f2d8950623823d8e61c`
- Date: 2026-12-07T19:18:16+05:30
- Files:
  - `M	crates/larp-gpu/src/pipeline.rs`
  - `M	crates/larp-gpu/src/pipeline/blobs.rs`
  - `M	crates/larp-gpu/src/pipeline/blobs/hardware_test.rs`
  - `M	crates/larp-gpu/src/pipeline/blobs/tests.rs`
  - `M	crates/larp-gpu/src/pipeline/created.rs`
  - `M	crates/larp-gpu/src/pipeline/host.rs`
  - `M	crates/larp-gpu/src/pipeline/make.rs`
  - `A	crates/larp-gpu/src/pipeline/manifest.rs`
  - `M	crates/larp-gpu/src/pipeline/samplers.rs`
  - `M	crates/larp-gpu/src/shader_replace.rs`
  - `M	docs/environment-variables.md`
  - `M	docs/troubleshooting-and-crashes.md`

Exact patch: [`ecbd66eb0b5a7c6684629f2d8950623823d8e61c.patch`](../patches/larpcity-larp/ecbd66eb0b5a7c6684629f2d8950623823d8e61c.patch)

## perf(present): fast-path execute_own and skip redundant backbuffer barrier (#1448)

- Commit: `5807999432e8636aa619180ee2defe1999cb8c0e`
- Date: 2026-12-07T14:37:23Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`5807999432e8636aa619180ee2defe1999cb8c0e.patch`](../patches/larpcity-larp/5807999432e8636aa619180ee2defe1999cb8c0e.patch)

## test(gpu): wait for null-event fence waiters instead of a 2 s deadline (#2531)

- Commit: `5fda31e8e50a63da72f0828fafe9bb1646bfba4f`
- Date: 2026-12-07T16:15:10Z
- Files:
  - `M	crates/larp-gpu/src/fence.rs`

Exact patch: [`5fda31e8e50a63da72f0828fafe9bb1646bfba4f.patch`](../patches/larpcity-larp/5fda31e8e50a63da72f0828fafe9bb1646bfba4f.patch)

## test(gpu): wait for the blob writer instead of a 5 s deadline (#2532)

- Commit: `2156be0f411b39d2c17781c2708331424d52f038`
- Date: 2026-12-07T16:15:14Z
- Files:
  - `M	crates/larp-gpu/src/pipeline/blobs/tests.rs`

Exact patch: [`2156be0f411b39d2c17781c2708331424d52f038.patch`](../patches/larpcity-larp/2156be0f411b39d2c17781c2708331424d52f038.patch)

## fix(gpu): drop a reallocated big block's entry before the inner realloc frees it (#2537)

- Commit: `7d92e8633f23851015d5bb102698ec1d22e0b702`
- Date: 2026-12-07T16:15:18Z
- Files:
  - `M	crates/larp-gpu/src/copystat.rs`

Exact patch: [`7d92e8633f23851015d5bb102698ec1d22e0b702.patch`](../patches/larpcity-larp/7d92e8633f23851015d5bb102698ec1d22e0b702.patch)

## test(gpu): skip the cross-device half when WARP is the hardware device (#2603)

- Commit: `9f10b05d13ef5087498035d00c253812afdf7fd1`
- Date: 2026-12-07T16:15:20Z
- Files:
  - `M	crates/larp-gpu/src/pipeline/host.rs`

Exact patch: [`9f10b05d13ef5087498035d00c253812afdf7fd1.patch`](../patches/larpcity-larp/9f10b05d13ef5087498035d00c253812afdf7fd1.patch)

## perf(gpu): deduplicate redundant fixed-function state calls and avoid depth-bounds QI (#1557)

- Commit: `54bf91a70f6b550ae905125411ee8e2e38b347ef`
- Date: 2026-12-07T16:19:55Z
- Files:
  - `M	crates/larp-gpu/src/draw.rs`

Exact patch: [`54bf91a70f6b550ae905125411ee8e2e38b347ef.patch`](../patches/larpcity-larp/54bf91a70f6b550ae905125411ee8e2e38b347ef.patch)

## perf(gpu): skip submitting untouched empty command lists to ExecuteCommandLists (#1230)

- Commit: `d964563723d1cf918d080f8afd31179817e9037c`
- Date: 2026-12-07T16:20:06Z
- Files:
  - `M	crates/larp-gpu/src/allocators.rs`
  - `M	crates/larp-gpu/src/barriers.rs`
  - `M	crates/larp-gpu/src/cardzones.rs`
  - `M	crates/larp-gpu/src/host.rs`
  - `M	crates/larp-gpu/src/list.rs`
  - `M	crates/larp-gpu/src/perf_flags.rs`
  - `M	crates/larp-gpu/src/query.rs`
  - `M	crates/larp-gpu/src/rt.rs`

Exact patch: [`d964563723d1cf918d080f8afd31179817e9037c.patch`](../patches/larpcity-larp/d964563723d1cf918d080f8afd31179817e9037c.patch)

## fix(gpu): persist pipeline blobs for headless adapters (#1453)

- Commit: `4541604a9aa32f54101c064ce861c33b7eae4ca8`
- Date: 2026-12-07T17:12:58Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`4541604a9aa32f54101c064ce861c33b7eae4ca8.patch`](../patches/larpcity-larp/4541604a9aa32f54101c064ce861c33b7eae4ca8.patch)

## hle: log and crash-log a hook's lost return before aborting (#2470) (#2516)

- Commit: `6410ff7e92b16179f995fc42708895a9ccb3909f`
- Date: 2026-12-07T17:35:55Z
- Files:
  - `M	apps/larp/src/copyback.rs`
  - `M	crates/larp-hle/src/lib.rs`
  - `M	crates/larp-hle/src/mapmouse.rs`
  - `M	crates/larp-hle/src/mousehook.rs`
  - `M	crates/larp-hle/src/vehicle.rs`

Exact patch: [`6410ff7e92b16179f995fc42708895a9ccb3909f.patch`](../patches/larpcity-larp/6410ff7e92b16179f995fc42708895a9ccb3909f.patch)

## fix(gpu): refuse GPUs missing barycentrics or mesh shaders at startup (#2761)

- Commit: `de9b7f49291f741218c389ee81f10ad75bd7f022`
- Date: 2026-12-07T17:43:13Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`de9b7f49291f741218c389ee81f10ad75bd7f022.patch`](../patches/larpcity-larp/de9b7f49291f741218c389ee81f10ad75bd7f022.patch)

## fix(loader/crash): use wrapping_mul in clwb_loop emulation (#2288)

- Commit: `709f863988276ba1878ed32be9fdfd1c7dcf6eba`
- Date: 2026-12-07T17:55:21Z
- Files:
  - `M	crates/larp-loader/src/crash.rs`

Exact patch: [`709f863988276ba1878ed32be9fdfd1c7dcf6eba.patch`](../patches/larpcity-larp/709f863988276ba1878ed32be9fdfd1c7dcf6eba.patch)

## fix(hooks): wrap the range allocator's slot ensure in its own lock (#709)

- Commit: `7c24b49b3ecb252393a9cce9dc21b18e5b36b869`
- Date: 2026-12-07T18:06:53Z
- Files:
  - `M	apps/larp/src/hooks.rs`
  - `M	apps/larp/src/run.rs`
  - `M	crates/larp-game/src/hooks.rs`

Exact patch: [`7c24b49b3ecb252393a9cce9dc21b18e5b36b869.patch`](../patches/larpcity-larp/7c24b49b3ecb252393a9cce9dc21b18e5b36b869.patch)

## docs(agents): link #2714 issue backlog, #2704 PR rebase backlog, and require cache state in bug reports (#2867)

- Commit: `2fa704f5c917bcc1f97bff456bdb2f4db5f47d10`
- Date: 2026-12-08T00:24:46+05:30
- Files:
  - `M	AGENTS.md`

Exact patch: [`2fa704f5c917bcc1f97bff456bdb2f4db5f47d10.patch`](../patches/larpcity-larp/2fa704f5c917bcc1f97bff456bdb2f4db5f47d10.patch)

## fix(ci): label issues by the platform picked in the issue form (#1978)

- Commit: `a2c38dfeacde260a3c16b25be4737ae1c9372759`
- Date: 2026-12-07T18:53:56Z
- Files:
  - `M	.github/workflows/issue-triage.yml`

Exact patch: [`a2c38dfeacde260a3c16b25be4737ae1c9372759.patch`](../patches/larpcity-larp/a2c38dfeacde260a3c16b25be4737ae1c9372759.patch)

## ci(guardrails): list undocumented LARP_ settings a PR reads (#2012)

- Commit: `34665d3c57157cb88946aeaf4a05d04ba7ace3b1`
- Date: 2026-12-07T18:53:59Z
- Files:
  - `M	.github/workflows/pr-guardrails.yml`

Exact patch: [`34665d3c57157cb88946aeaf4a05d04ba7ace3b1.patch`](../patches/larpcity-larp/34665d3c57157cb88946aeaf4a05d04ba7ace3b1.patch)

## build(dxc): compile large replacement shaders in the parallel pool (#2240)

- Commit: `b5493a32a9e116466b73d39c9fcdf40267fe6e8a`
- Date: 2026-12-07T18:54:02Z
- Files:
  - `M	apps/larp/build.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`b5493a32a9e116466b73d39c9fcdf40267fe6e8a.patch`](../patches/larpcity-larp/b5493a32a9e116466b73d39c9fcdf40267fe6e8a.patch)

## fix(larp-gpu): fix ResourceDesc1 64-byte ABI and allocation_info2 stride (#1825)

- Commit: `d165fd67c6bd3c5afce75e59f1d4b63d87fe5c92`
- Date: 2026-12-07T18:57:40Z
- Files:
  - `M	crates/larp-gpu/src/resource.rs`

Exact patch: [`d165fd67c6bd3c5afce75e59f1d4b63d87fe5c92.patch`](../patches/larpcity-larp/d165fd67c6bd3c5afce75e59f1d4b63d87fe5c92.patch)

## fix(input): route presenter window messages and retarget Raw Input on capture (#2772)

- Commit: `0aa3fc8ab3cffd76b054fc397b6c2c4c85a20c34`
- Date: 2026-12-07T18:58:54Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`
  - `M	crates/larp-gpu/src/lib.rs`
  - `M	crates/larp-hle/src/modules/gameinput/mouse.rs`
  - `M	crates/larp-hle/src/modules/lifecycle.rs`
  - `M	crates/larp-hle/src/settings.rs`

Exact patch: [`0aa3fc8ab3cffd76b054fc397b6c2c4c85a20c34.patch`](../patches/larpcity-larp/0aa3fc8ab3cffd76b054fc397b6c2c4c85a20c34.patch)

## perf(shader): opt-in NVIDIA host float forms (LARP_HOST_FLOAT) (#484)

- Commit: `2502e452a6eb28364c1cb64bbeadfaba613c9898`
- Date: 2026-12-07T19:05:19Z
- Files:
  - `M	apps/larp/src/translate.rs`
  - `M	crates/larp-gpu/src/host.rs`
  - `M	crates/larp-gpu/src/shader_cache.rs`
  - `M	crates/larp-shader/src/emit/bitcode.rs`
  - `M	crates/larp-shader/src/emit/buffer_tests.rs`
  - `M	crates/larp-shader/src/emit/lower.rs`
  - `M	crates/larp-shader/src/emit/mod.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`2502e452a6eb28364c1cb64bbeadfaba613c9898.patch`](../patches/larpcity-larp/2502e452a6eb28364c1cb64bbeadfaba613c9898.patch)

## fix(ci): add kedr-nas and fallback public seeds to radicle-mirror workflow (#2928)

- Commit: `a9f495c2e63d62f8e0c13c52730a2cb30e3f8e72`
- Date: 2026-12-08T01:18:17+05:30
- Files:
  - `M	.github/workflows/radicle-mirror.yml`

Exact patch: [`a9f495c2e63d62f8e0c13c52730a2cb30e3f8e72.patch`](../patches/larpcity-larp/a9f495c2e63d62f8e0c13c52730a2cb30e3f8e72.patch)

## fix(config): trim and unquote LARP_CACHE_DIR/LARP_DATA_DIR/LARP_GAME_DIR (#2743)

- Commit: `2b3d97a89589dcf484d04e8b932285d507eec208`
- Date: 2026-12-07T19:46:36Z
- Files:
  - `M	crates/larp-core/src/config.rs`

Exact patch: [`2b3d97a89589dcf484d04e8b932285d507eec208.patch`](../patches/larpcity-larp/2b3d97a89589dcf484d04e8b932285d507eec208.patch)

## feat: report peak GPU memory in frame reports (#2679)

- Commit: `d3c32116cd0e5e9f6b7d66c57383c363766402a1`
- Date: 2026-12-07T19:46:51Z
- Files:
  - `M	tools/frame-report/README.md`
  - `M	tools/frame-report/frame_report.py`
  - `M	tools/frame-report/test_frame_report.py`

Exact patch: [`d3c32116cd0e5e9f6b7d66c57383c363766402a1.patch`](../patches/larpcity-larp/d3c32116cd0e5e9f6b7d66c57383c363766402a1.patch)

## fix(tools/pr-groups): write the report as UTF-8 when stdout is redirected (#2638)

- Commit: `fb79b97751a1466ca4ccab293bd441c0ca4a2055`
- Date: 2026-12-07T19:47:07Z
- Files:
  - `M	tools/pr-groups/pr_groups.py`
  - `M	tools/pr-groups/test_pr_groups.py`

Exact patch: [`fb79b97751a1466ca4ccab293bd441c0ca4a2055.patch`](../patches/larpcity-larp/fb79b97751a1466ca4ccab293bd441c0ca4a2055.patch)

## fix(tools/measure): drop the byte order mark of UTF-16 files in analyze.py (#2602)

- Commit: `884010f7f237584912b8a03b7eedd12d5216454c`
- Date: 2026-12-07T19:47:14Z
- Files:
  - `M	tools/measure/analyze.py`
  - `M	tools/measure/tests/test_analyze.py`

Exact patch: [`884010f7f237584912b8a03b7eedd12d5216454c.patch`](../patches/larpcity-larp/884010f7f237584912b8a03b7eedd12d5216454c.patch)

## fix(tools/pr-groups): read gh output as UTF-8, not the locale's code page (#2590)

- Commit: `9bd4b778ce8a763c4050bad5b729fe4146aeb4cc`
- Date: 2026-12-07T19:47:22Z
- Files:
  - `M	tools/pr-groups/pr_groups.py`
  - `M	tools/pr-groups/test_pr_groups.py`

Exact patch: [`9bd4b778ce8a763c4050bad5b729fe4146aeb4cc.patch`](../patches/larpcity-larp/9bd4b778ce8a763c4050bad5b729fe4146aeb4cc.patch)

## Mask Windows and Proton profile paths in zip-logs text entries (#2576)

- Commit: `344f390ea96ba1e57f99718e57cc9b6dfe2e48cb`
- Date: 2026-12-07T19:47:29Z
- Files:
  - `M	README.md`
  - `M	apps/larp/src/main.rs`
  - `M	apps/larp/src/ziplogs.rs`
  - `M	docs/environment-variables.md`
  - `M	docs/troubleshooting-and-crashes.md`

Exact patch: [`344f390ea96ba1e57f99718e57cc9b6dfe2e48cb.patch`](../patches/larpcity-larp/344f390ea96ba1e57f99718e57cc9b6dfe2e48cb.patch)

## docs(agents,pr-template): require issue/repro proof and explicit bloat/overengineering gate (#2963)

- Commit: `ec5e99e486e213d5ed7eacdfe8dd7e49181237e0`
- Date: 2026-12-08T01:47:21+05:30
- Files:
  - `M	.github/PULL_REQUEST_TEMPLATE.md`
  - `M	AGENTS.md`

Exact patch: [`ec5e99e486e213d5ed7eacdfe8dd7e49181237e0.patch`](../patches/larpcity-larp/ec5e99e486e213d5ed7eacdfe8dd7e49181237e0.patch)

## fix(loader): check rel32 reach in static-TLS patch, not truncate (#2476)

- Commit: `5e6f4970fd6877ced4dec8bc1264a8a709875f55`
- Date: 2026-12-07T19:47:51Z
- Files:
  - `M	crates/larp-loader/src/tls.rs`

Exact patch: [`5e6f4970fd6877ced4dec8bc1264a8a709875f55.patch`](../patches/larpcity-larp/5e6f4970fd6877ced4dec8bc1264a8a709875f55.patch)

## fix(xma): stop next_frame scan on 0x7fff end sentinel (#2428)

- Commit: `4869b47564f9271f5a85c5ac80cf4bee22b39dbb`
- Date: 2026-12-07T19:48:09Z
- Files:
  - `M	crates/larp-formats/src/xma.rs`

Exact patch: [`4869b47564f9271f5a85c5ac80cf4bee22b39dbb.patch`](../patches/larpcity-larp/4869b47564f9271f5a85c5ac80cf4bee22b39dbb.patch)

## fix(pe/implib): count oversized archive member instead of failing parse (#2325)

- Commit: `76fe0d358a525a0d89cf9d8dae0c7d733a1dbb56`
- Date: 2026-12-07T19:48:33Z
- Files:
  - `M	crates/larp-pe/src/implib.rs`

Exact patch: [`76fe0d358a525a0d89cf9d8dae0c7d733a1dbb56.patch`](../patches/larpcity-larp/76fe0d358a525a0d89cf9d8dae0c7d733a1dbb56.patch)

## fix(gpu): refuse rectangles draws whose scratch size overflows u64 (#2251)

- Commit: `f243a15a8f955f5ee025acf6683884f8bec4553b`
- Date: 2026-12-07T19:49:12Z
- Files:
  - `M	crates/larp-gpu/src/draw.rs`

Exact patch: [`f243a15a8f955f5ee025acf6683884f8bec4553b.patch`](../patches/larpcity-larp/f243a15a8f955f5ee025acf6683884f8bec4553b.patch)

## fix(pipeline): retry with fresh name on stale .tmp cache file (#2161)

- Commit: `29ca96b06a568d3c6504ad3fedaea9e4fdb925b9`
- Date: 2026-12-07T19:49:39Z
- Files:
  - `M	crates/larp-pipeline/src/cache.rs`

Exact patch: [`29ca96b06a568d3c6504ad3fedaea9e4fdb925b9.patch`](../patches/larpcity-larp/29ca96b06a568d3c6504ad3fedaea9e4fdb925b9.patch)

## fix(gpu): guard probe's target shape before CopyTextureRegion (#2154)

- Commit: `f91f97b32a0a7eb74447c964586f7a6574c84f67`
- Date: 2026-12-07T19:49:45Z
- Files:
  - `M	crates/larp-gpu/src/capture.rs`

Exact patch: [`f91f97b32a0a7eb74447c964586f7a6574c84f67.patch`](../patches/larpcity-larp/f91f97b32a0a7eb74447c964586f7a6574c84f67.patch)

## fix(ci): keep Radicle mirror node alive 180s for seed fetch and set cancel-in-progress: false (#3002)

- Commit: `1c8a70f16cb8cbb44c335c658528e73402c19bed`
- Date: 2026-12-08T02:16:59+05:30
- Files:
  - `M	.github/workflows/radicle-mirror.yml`

Exact patch: [`1c8a70f16cb8cbb44c335c658528e73402c19bed.patch`](../patches/larpcity-larp/1c8a70f16cb8cbb44c335c658528e73402c19bed.patch)

## fix(hle/settings): say NVIDIA's shader heap size in play.log at the start (#2988)

- Commit: `84fc01691daaad0d879672c470e5c5860f0cb4a7`
- Date: 2026-12-08T02:21:53+05:30
- Files:
  - `M	crates/larp-hle/src/settings/extra.rs`

Exact patch: [`84fc01691daaad0d879672c470e5c5860f0cb4a7.patch`](../patches/larpcity-larp/84fc01691daaad0d879672c470e5c5860f0cb4a7.patch)

## fix(hle/apu): skip Opus decode on empty drain/FLUSH in DECODE_CONVERT_OPUS (#2036)

- Commit: `01fc6614075e13bcb012d3e4d5e573a657b0a3af`
- Date: 2026-12-07T19:50:20Z
- Files:
  - `M	crates/larp-hle/src/modules/apu.rs`

Exact patch: [`01fc6614075e13bcb012d3e4d5e573a657b0a3af.patch`](../patches/larpcity-larp/01fc6614075e13bcb012d3e4d5e573a657b0a3af.patch)

## fix(dlss): fall back to preset M for LARP_DLSS_PRESET numbers NGX lacks, and document the variable (#1131) (#1408)

- Commit: `823a7adc60508a028e1a43df42c24c81956a7b76`
- Date: 2026-12-07T19:51:22Z
- Files:
  - `M	crates/larp-gpu/src/dlss.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`823a7adc60508a028e1a43df42c24c81956a7b76.patch`](../patches/larpcity-larp/823a7adc60508a028e1a43df42c24c81956a7b76.patch)

## Fix Streamline frame generation reprojection and history resets (#590)

- Commit: `6b3e6c001d546e71da14c8bc9ee2f89c79adc716`
- Date: 2026-12-07T19:51:42Z
- Files:
  - `M	crates/larp-gpu/src/dlssfg.rs`
  - `M	crates/larp-gpu/src/slfg.rs`

Exact patch: [`6b3e6c001d546e71da14c8bc9ee2f89c79adc716.patch`](../patches/larpcity-larp/6b3e6c001d546e71da14c8bc9ee2f89c79adc716.patch)

## fix(gpu): normalize invalid enhanced barrier scopes (#2389)

- Commit: `365b2487c9cb95b8ae49d216f0550e5b7ccb26cd`
- Date: 2026-12-07T19:52:52Z
- Files:
  - `M	crates/larp-gpu/src/barriers.rs`

Exact patch: [`365b2487c9cb95b8ae49d216f0550e5b7ccb26cd.patch`](../patches/larpcity-larp/365b2487c9cb95b8ae49d216f0550e5b7ccb26cd.patch)

## fix(gpu): order sparse unmaps after copy queue writes (#2378)

- Commit: `0cf2a35fb573cf9fec587e3827f52be911403a97`
- Date: 2026-12-07T19:52:58Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`0cf2a35fb573cf9fec587e3827f52be911403a97.patch`](../patches/larpcity-larp/0cf2a35fb573cf9fec587e3827f52be911403a97.patch)

## docs: explain runtime and shader options (#2336)

- Commit: `4ea78578c7be5351da49669568f502fc72fac115`
- Date: 2026-12-07T19:53:13Z
- Files:
  - `M	docs/environment-variables.md`

Exact patch: [`4ea78578c7be5351da49669568f502fc72fac115.patch`](../patches/larpcity-larp/4ea78578c7be5351da49669568f502fc72fac115.patch)

## Merge pull request #2977 from larpcity/merge/v1.2.4-into-main

- Commit: `e8ab3cf4e9825cf5262eda311b1053cd1faa5967`
- Date: 2026-12-08T02:43:09+05:30
- Files:

Exact patch: [`e8ab3cf4e9825cf5262eda311b1053cd1faa5967.patch`](../patches/larpcity-larp/e8ab3cf4e9825cf5262eda311b1053cd1faa5967.patch)

## test(gpu): pin the pipeline hold priority default to below (supersedes #1109) (#2072)

- Commit: `86c355019210c24416a4a7ef660824095a685072`
- Date: 2026-12-07T19:54:57Z
- Files:
  - `M	crates/larp-gpu/src/pipeline/make.rs`

Exact patch: [`86c355019210c24416a4a7ef660824095a685072.patch`](../patches/larpcity-larp/86c355019210c24416a4a7ef660824095a685072.patch)

## fix(gpu/readbacks): fix seqlock ordering and stale-hash race in closing()/check() (#1774)

- Commit: `590f3e7db5360b96c8e0d07f8f6d08cd9ea3c698`
- Date: 2026-12-07T19:56:47Z
- Files:
  - `M	crates/larp-gpu/src/copyback/readbacks.rs`
  - `M	crates/larp-gpu/src/copyback/readbacks/tests.rs`

Exact patch: [`590f3e7db5360b96c8e0d07f8f6d08cd9ea3c698.patch`](../patches/larpcity-larp/590f3e7db5360b96c8e0d07f8f6d08cd9ea3c698.patch)

## tools: include hitches in fallback PresentMon FPS (#2847)

- Commit: `2782428cbbe348e69b19f96a9e99b538197ec0b2`
- Date: 2026-12-07T21:22:36Z
- Files:
  - `M	tools/measure/analyze.py`
  - `M	tools/measure/tests/test_analyze.py`

Exact patch: [`2782428cbbe348e69b19f96a9e99b538197ec0b2.patch`](../patches/larpcity-larp/2782428cbbe348e69b19f96a9e99b538197ec0b2.patch)

## fix(input): map vehicle headlights to Xbox X (#2747)

- Commit: `5d6dee048622a1aca17cba2329b84d1accbc6fb3`
- Date: 2026-12-07T21:22:42Z
- Files:
  - `M	crates/larp-hle/src/modules/gameinput/mouse.rs`
  - `M	docs/controls.example.ini`

Exact patch: [`5d6dee048622a1aca17cba2329b84d1accbc6fb3.patch`](../patches/larpcity-larp/5d6dee048622a1aca17cba2329b84d1accbc6fb3.patch)

## fix(tools/frame-report): read a UTF-16 log, as Windows PowerShell saves it (#2644)

- Commit: `c38637fd6c9791db09298ed51da6d3817df77cd8`
- Date: 2026-12-07T21:22:48Z
- Files:
  - `M	tools/frame-report/frame_report.py`
  - `M	tools/frame-report/test_frame_report.py`

Exact patch: [`c38637fd6c9791db09298ed51da6d3817df77cd8.patch`](../patches/larpcity-larp/c38637fd6c9791db09298ed51da6d3817df77cd8.patch)

## fix(gpu): Streamline checks the card the host device is made on (#617) (#655)

- Commit: `f541e3ec0c7743353ec2cda882b547605320f181`
- Date: 2026-12-07T21:22:54Z
- Files:
  - `M	crates/larp-gpu/src/slfg.rs`

Exact patch: [`f541e3ec0c7743353ec2cda882b547605320f181.patch`](../patches/larpcity-larp/f541e3ec0c7743353ec2cda882b547605320f181.patch)

## gpu: keep the warm manifest when Tracy settings change (#2667)

- Commit: `bf4bcefcaa892c4966ddc4e6b78c6f7585d8bb08`
- Date: 2026-12-07T22:01:32Z
- Files:
  - `M	crates/larp-gpu/src/pipeline/manifest.rs`

Exact patch: [`bf4bcefcaa892c4966ddc4e6b78c6f7585d8bb08.patch`](../patches/larpcity-larp/bf4bcefcaa892c4966ddc4e6b78c6f7585d8bb08.patch)

## fix(pipeline): hash the host float mode in the warm manifest identity (#3059)

- Commit: `f288cf6f796d98e8fed84c9d70b9ff356efc9338`
- Date: 2026-12-07T22:16:12Z
- Files:
  - `M	crates/larp-gpu/src/pipeline/manifest.rs`

Exact patch: [`f288cf6f796d98e8fed84c9d70b9ff356efc9338.patch`](../patches/larpcity-larp/f288cf6f796d98e8fed84c9d70b9ff356efc9338.patch)

## fix(larp): stop quiet title watchdog before image unload (#2248)

- Commit: `371c2afc494554425a1ffbfdae38da6c24828836`
- Date: 2026-12-07T22:35:04Z
- Files:
  - `M	apps/larp/src/run.rs`

Exact patch: [`371c2afc494554425a1ffbfdae38da6c24828836.patch`](../patches/larpcity-larp/371c2afc494554425a1ffbfdae38da6c24828836.patch)

## Merge pull request #3153 from larpcity/revert/484-for-v1.3.0

- Commit: `cb5d7f63daea6511946979887c7ffceb70fa6669`
- Date: 2026-12-08T04:26:41+05:30
- Files:

Exact patch: [`cb5d7f63daea6511946979887c7ffceb70fa6669.patch`](../patches/larpcity-larp/cb5d7f63daea6511946979887c7ffceb70fa6669.patch)

## fix(pe): reject sections beyond SizeOfImage (#3180)

- Commit: `c023d6e62ff92d5bb3fce3e5402cc67eb3e8332b`
- Date: 2026-12-07T23:18:45Z
- Files:
  - `M	crates/larp-pe/src/image.rs`

Exact patch: [`c023d6e62ff92d5bb3fce3e5402cc67eb3e8332b.patch`](../patches/larpcity-larp/c023d6e62ff92d5bb3fce3e5402cc67eb3e8332b.patch)

## fix(gpu): leave a buffer view the title made with no elements null without a warning (#2493)

- Commit: `4c169683d0beece62e50dea161f34630344b3a93`
- Date: 2026-12-07T23:22:29Z
- Files:
  - `M	crates/larp-gpu/src/descriptor/host.rs`

Exact patch: [`4c169683d0beece62e50dea161f34630344b3a93.patch`](../patches/larpcity-larp/4c169683d0beece62e50dea161f34630344b3a93.patch)

## fix(gpu): read a DRED page fault cut to 48 bits as its sign-extended address (#2484)

- Commit: `0e5d599f577a93f8d05b0182d0ec17ddfd77c249`
- Date: 2026-12-07T23:22:36Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`0e5d599f577a93f8d05b0182d0ec17ddfd77c249.patch`](../patches/larpcity-larp/0e5d599f577a93f8d05b0182d0ec17ddfd77c249.patch)

## fix(loader): guard replay TLS and snapshot slot count (#2274)

- Commit: `7583859cd0d9243fef9755768d84e88d3b2bb919`
- Date: 2026-12-07T23:42:38Z
- Files:
  - `M	crates/larp-loader/src/replay.rs`

Exact patch: [`7583859cd0d9243fef9755768d84e88d3b2bb919.patch`](../patches/larpcity-larp/7583859cd0d9243fef9755768d84e88d3b2bb919.patch)

## test(gpu): cover copy queue ordering before sparse tile unmaps (#3215)

- Commit: `f9fca02bf5d405ba402f23ea88319caf29f418f5`
- Date: 2026-12-07T23:45:59Z
- Files:
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`f9fca02bf5d405ba402f23ea88319caf29f418f5.patch`](../patches/larpcity-larp/f9fca02bf5d405ba402f23ea88319caf29f418f5.patch)

## fix(audio): diagnose SpatialInitFn COM failures and fall back to a working spatial endpoint (#3179)

- Commit: `fd0e1aacc9c9d51a583e1fc6406117824519f2a7`
- Date: 2026-12-07T23:54:53Z
- Files:
  - `M	apps/larp/src/hooks.rs`
  - `M	apps/larp/src/run.rs`
  - `M	crates/larp-game/src/hooks.rs`
  - `M	crates/larp-hle/src/lib.rs`
  - `A	crates/larp-hle/src/spatial_fallback.rs`

Exact patch: [`fd0e1aacc9c9d51a583e1fc6406117824519f2a7.patch`](../patches/larpcity-larp/fd0e1aacc9c9d51a583e1fc6406117824519f2a7.patch)

## fix(zip-logs): redact the user's own profile folder by its exact path (#3202)

- Commit: `446ff86636759a7a821b21ab7c88bb9fd3ad1f88`
- Date: 2026-12-08T00:08:24Z
- Files:
  - `M	apps/larp/src/ziplogs.rs`

Exact patch: [`446ff86636759a7a821b21ab7c88bb9fd3ad1f88.patch`](../patches/larpcity-larp/446ff86636759a7a821b21ab7c88bb9fd3ad1f88.patch)

## docs: rules for maintaining the backlog issues (#3101)

- Commit: `645cc1973058ea5df7b40328d125e0ac2d347fab`
- Date: 2026-12-08T00:19:17Z
- Files:
  - `M	AGENTS.md`
  - `A	docs/backlog-maintenance.md`

Exact patch: [`645cc1973058ea5df7b40328d125e0ac2d347fab.patch`](../patches/larpcity-larp/645cc1973058ea5df7b40328d125e0ac2d347fab.patch)

## docs: describe the translate game-directory fallback (#3154)

- Commit: `782b23ef62ab9354c46f0168fe14445eec4105da`
- Date: 2026-12-08T02:14:39Z
- Files:
  - `M	AGENTS.md`

Exact patch: [`782b23ef62ab9354c46f0168fe14445eec4105da.patch`](../patches/larpcity-larp/782b23ef62ab9354c46f0168fe14445eec4105da.patch)

## test(dstorage): run the mip-buffer tests one at a time (#3216)

- Commit: `d4ebcd8b8e80d9ad18b70c468de7841473781b60`
- Date: 2026-12-08T02:14:50Z
- Files:
  - `M	crates/larp-hle/src/modules/dstorage.rs`

Exact patch: [`d4ebcd8b8e80d9ad18b70c468de7841473781b60.patch`](../patches/larpcity-larp/d4ebcd8b8e80d9ad18b70c468de7841473781b60.patch)

## fix(larp-gpu): saturate the input element running offset in elements() (#3245)

- Commit: `9adc437fafd7c30a9ca7401fad47661eb5a17086`
- Date: 2026-12-08T02:21:24Z
- Files:
  - `M	crates/larp-gpu/src/pipeline/host.rs`
  - `M	crates/larp-gpu/src/pipeline/host/tests.rs`

Exact patch: [`9adc437fafd7c30a9ca7401fad47661eb5a17086.patch`](../patches/larpcity-larp/9adc437fafd7c30a9ca7401fad47661eb5a17086.patch)

## fix(hle/media): reject UNC file: URLs in media::local (#2310)

- Commit: `4a9ded8fafb6ecc636f51a8ca88d1c27ea0b7ff9`
- Date: 2026-12-08T02:21:30Z
- Files:
  - `M	crates/larp-hle/src/modules/media.rs`

Exact patch: [`4a9ded8fafb6ecc636f51a8ca88d1c27ea0b7ff9.patch`](../patches/larpcity-larp/4a9ded8fafb6ecc636f51a8ca88d1c27ea0b7ff9.patch)

## fix(core/policy): resolve .. components in non-existing paths (#2317)

- Commit: `2a9b9f017b283faf792c57195cc338c90fec7288`
- Date: 2026-12-08T02:21:35Z
- Files:
  - `M	crates/larp-core/src/policy.rs`

Exact patch: [`2a9b9f017b283faf792c57195cc338c90fec7288.patch`](../patches/larpcity-larp/2a9b9f017b283faf792c57195cc338c90fec7288.patch)

## fix(gpu/rt): scan all block records when sizing packed index buffers (#2282)

- Commit: `e94d3ce225ec4f49c756bb160a4a725690b8263e`
- Date: 2026-12-08T02:21:40Z
- Files:
  - `M	crates/larp-gpu/src/bvh.rs`

Exact patch: [`e94d3ce225ec4f49c756bb160a4a725690b8263e.patch`](../patches/larpcity-larp/e94d3ce225ec4f49c756bb160a4a725690b8263e.patch)

## fix(input): isolate flight-claimed triggers and IJKL from throttle and camera fallbacks (#3212)

- Commit: `43620b3f9fe44dc833cb0224ede17bd73ab01c82`
- Date: 2026-12-08T02:21:45Z
- Files:
  - `M	crates/larp-hle/src/modules/gameinput/mouse.rs`
  - `M	docs/controls-and-input.md`

Exact patch: [`43620b3f9fe44dc833cb0224ede17bd73ab01c82.patch`](../patches/larpcity-larp/43620b3f9fe44dc833cb0224ede17bd73ab01c82.patch)

## Descriptors: a sampler's record in a heap of views becomes a null view (supersedes #665) (#3196)

- Commit: `c5afd02d7601963fae1d01bc31e0920f953189d7`
- Date: 2026-12-08T02:21:50Z
- Files:
  - `M	crates/larp-gpu/src/descriptor/host.rs`

Exact patch: [`c5afd02d7601963fae1d01bc31e0920f953189d7.patch`](../patches/larpcity-larp/c5afd02d7601963fae1d01bc31e0920f953189d7.patch)

## fix(gpu/queue): held queue waits and signals retain a reference to their fence (#3033)

- Commit: `6e1c82a249eb1ccbfc7827e426aa54cdb86d12d6`
- Date: 2026-12-08T02:21:55Z
- Files:
  - `M	crates/larp-gpu/src/fence.rs`
  - `M	crates/larp-gpu/src/host.rs`
  - `M	crates/larp-gpu/src/queue.rs`

Exact patch: [`6e1c82a249eb1ccbfc7827e426aa54cdb86d12d6.patch`](../patches/larpcity-larp/6e1c82a249eb1ccbfc7827e426aa54cdb86d12d6.patch)

## docs: add cache/data folder FAQ and config path check (#626)

- Commit: `37fa8a2be5941cbd362cd4a40d1e62c5a3bbc211`
- Date: 2026-12-08T05:52:41Z
- Files:
  - `M	docs/environment-variables.md`
  - `M	docs/faq.md`

Exact patch: [`37fa8a2be5941cbd362cd4a40d1e62c5a3bbc211.patch`](../patches/larpcity-larp/37fa8a2be5941cbd362cd4a40d1e62c5a3bbc211.patch)

## docs: record native Windows 5090 texture cache measurements (#1556)

- Commit: `2d910baf14c8a41cf5c618977c013b5adf88aeea`
- Date: 2026-12-08T07:44:33Z
- Files:
  - `M	docs/environment-variables.md`

Exact patch: [`2d910baf14c8a41cf5c618977c013b5adf88aeea.patch`](../patches/larpcity-larp/2d910baf14c8a41cf5c618977c013b5adf88aeea.patch)

## fix(loader): clamp LARP_STACKS schedule times so overflow cannot panic (#3250)

- Commit: `4d6b1c2a1733fc03ed28d3618eea4917d5c42fc9`
- Date: 2026-12-08T07:44:37Z
- Files:
  - `M	crates/larp-loader/src/stacks.rs`

Exact patch: [`4d6b1c2a1733fc03ed28d3618eea4917d5c42fc9.patch`](../patches/larpcity-larp/4d6b1c2a1733fc03ed28d3618eea4917d5c42fc9.patch)

## perf(gpu): deduplicate copyback sources without scratch Vec (#2226)

- Commit: `3e6c00c0ac806d8a910014dff6cb6ad297faf969`
- Date: 2026-12-08T07:44:40Z
- Files:
  - `M	crates/larp-gpu/src/copyback.rs`

Exact patch: [`3e6c00c0ac806d8a910014dff6cb6ad297faf969.patch`](../patches/larpcity-larp/3e6c00c0ac806d8a910014dff6cb6ad297faf969.patch)

## perf(gpu): reuse buffer object range scratch (#2338)

- Commit: `fdb35be7c1f42c9f47eaa3ba692e26111404b129`
- Date: 2026-12-08T07:44:43Z
- Files:
  - `M	crates/larp-gpu/src/bufobj.rs`

Exact patch: [`fdb35be7c1f42c9f47eaa3ba692e26111404b129.patch`](../patches/larpcity-larp/fdb35be7c1f42c9f47eaa3ba692e26111404b129.patch)

## gpu: warn when frame generation makes frames larger than the monitor (#2445) (#2480)

- Commit: `c99392f3c3fc8b8f2407fe78f4aff0e8a9071649`
- Date: 2026-12-08T07:44:48Z
- Files:
  - `M	crates/larp-gpu/src/dlssfg.rs`
  - `M	crates/larp-gpu/src/host.rs`

Exact patch: [`c99392f3c3fc8b8f2407fe78f4aff0e8a9071649.patch`](../patches/larpcity-larp/c99392f3c3fc8b8f2407fe78f4aff0e8a9071649.patch)

## feat(audio): add CPU reverb bypass (#2023)

- Commit: `355755b715e8dbbc3d5e6b3d678a7cc78b3b6ea2`
- Date: 2026-12-08T07:44:51Z
- Files:
  - `M	crates/larp-hle/src/modules/dsp.rs`
  - `M	docs/environment-variables.md`

Exact patch: [`355755b715e8dbbc3d5e6b3d678a7cc78b3b6ea2.patch`](../patches/larpcity-larp/355755b715e8dbbc3d5e6b3d678a7cc78b3b6ea2.patch)

## feat(hle): hold the world LOD scale at what lod_scale asks (#1937)

- Commit: `58a733cbf70fd91081d3b5f7a0b47bc103972aff`
- Date: 2026-12-08T07:44:56Z
- Files:
  - `M	apps/larp/src/hooks.rs`
  - `M	apps/larp/src/run.rs`
  - `M	crates/larp-game/src/hooks.rs`
  - `M	crates/larp-hle/src/settings.rs`

Exact patch: [`58a733cbf70fd91081d3b5f7a0b47bc103972aff.patch`](../patches/larpcity-larp/58a733cbf70fd91081d3b5f7a0b47bc103972aff.patch)

## fix(gpu): do not initialize host D3D12 device during shader replacement (#3238) (#3256)

- Commit: `072fb473e13e9f83873fee911f7689654cf4702d`
- Date: 2026-12-08T08:13:52Z
- Files:
  - `M	crates/larp-gpu/src/shader_replace.rs`

Exact patch: [`072fb473e13e9f83873fee911f7689654cf4702d.patch`](../patches/larpcity-larp/072fb473e13e9f83873fee911f7689654cf4702d.patch)

## fix(gpu): log the replacement folder taken, and the other sets that exist (#2918) (#3232)

- Commit: `34434050af46fa9c28fff3c71d8eac69e832ecc5`
- Date: 2026-12-08T08:13:55Z
- Files:
  - `M	crates/larp-gpu/src/shader_replace.rs`

Exact patch: [`34434050af46fa9c28fff3c71d8eac69e832ecc5.patch`](../patches/larpcity-larp/34434050af46fa9c28fff3c71d8eac69e832ecc5.patch)

## fix(pipeline): treat concurrent publisher's cache file as a hit (#2219)

- Commit: `1cfbb4d7e598a9d048fa44682ae316611537e0ee`
- Date: 2026-12-08T08:13:57Z
- Files:
  - `M	crates/larp-pipeline/src/cache.rs`

Exact patch: [`1cfbb4d7e598a9d048fa44682ae316611537e0ee.patch`](../patches/larpcity-larp/1cfbb4d7e598a9d048fa44682ae316611537e0ee.patch)

## Mods: leave the .asi beside ViceHook.dll to ViceHook (fixes error 126 / double load) (#2741)

- Commit: `95974ea7e1d8867c3a944a34c9b1ebf78adb32b6`
- Date: 2026-12-08T08:14:00Z
- Files:
  - `M	apps/larp/src/mods.rs`
  - `M	docs/controls-and-input.md`

Exact patch: [`95974ea7e1d8867c3a944a34c9b1ebf78adb32b6.patch`](../patches/larpcity-larp/95974ea7e1d8867c3a944a34c9b1ebf78adb32b6.patch)

## docs: list the runtime files a source build's larp.exe needs (#583) (#1835)

- Commit: `06c7b8573e2062678a3f8ee3e463ee9abffc2d48`
- Date: 2026-12-08T08:14:15Z
- Files:
  - `M	README.md`
  - `M	docs/troubleshooting-and-crashes.md`

Exact patch: [`06c7b8573e2062678a3f8ee3e463ee9abffc2d48.patch`](../patches/larpcity-larp/06c7b8573e2062678a3f8ee3e463ee9abffc2d48.patch)

