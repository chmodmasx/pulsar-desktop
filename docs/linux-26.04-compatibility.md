# Linux compatibility investigation (Ubuntu 26.04, Plasma 6.6.7)

Baseline: desktop ff6823391a4b1f4061880c4e38e7c6f23cc9ab46, core 9a963742fb6b0aa89ac68d923e9d3ee84b0e8232.
Observed on Pulsar v0.42.0 AppImage: successful P2P/authentication, zero video packets,
PipeWire EINVAL during buffer allocation, GStreamer not-negotiated. Native NVENC
SDK probe succeeds; bundled legacy GStreamer NVENC preset fails on NVIDIA 620.

## Candidate fixes

- Explicit min-buffers=1 in both portal capture pipeline builders. PipeWire
  0.3.48 default is 8, 1.6.2 default is 1. Recent KWin limits the available buffers.
- Modern NVENC preset P4 with ultra-low-latency tune for the 1.28 GStreamer build.
  Native SDK path is unchanged. Do not use this modern-only overlay on the legacy
  GStreamer 1.20 build.
- Build against Ubuntu 26.04 multimedia libraries, stage matching plugins (including
  videoconvertscale), preserve the original release workflow and main branch.
- Smoke test must honor selftest exit status and require actual PASS lines, not
  merely absence of a FAIL string.

The core is an independent upstream Git repository. The experimental workflow uses
an isolated pinned checkout with a small deterministic source overlay; it does not
modify the Cargo cache or upstream repository. The resulting lock is generated in CI.

## Validation boundaries

CI tests synthetic encoding and dependency loading, not a live KWin portal capture
or a physical NVIDIA GPU. Before declaring fixed: test AppImage on both PCs,
verify actual received video, then both directions, H.264 software and native NVENC,
720p/1080p, reconnect and streaming restart. Check zero recurring EINVAL and
nonzero video_pkts. Keep the original AppImage as rollback. This build is only
targeted at Ubuntu 26.04 x86_64; older glibc compatibility is not promised.

The DEB SONAME problem is separate: libmpv1 | libmpv2 cannot satisfy an ELF linked
to libmpv.so.1, and FFmpeg dependencies need to be derived from the actual linked
binaries. Do not claim the DEB is fixed or publish one in this experiment.
A robust upstream fix needs distro-specific DEBs and dependency/launch checks.
Do not change the user's system or disable security checks.

References:
- https://github.com/PipeWire/pipewire/blob/0.3.48/src/gst/gstpipewiresrc.c
- https://github.com/PipeWire/pipewire/blob/1.6.2/src/gst/gstpipewiresrc.c
- https://discourse.gstreamer.org/t/kwin-6-6-4-pipewire-1-6-2-broke-gstreamer-1-28-2/5806
- https://invent.kde.org/plasma/kwin/-/merge_requests/5502
- https://gstreamer.freedesktop.org/documentation/nvcodec/nvh264enc.html
- https://github.com/PulsarDesk/pulsar-desktop/issues/23

## test.1 real hardware result (2026-12-11)

On NVIDIA RTX 3090, driver 620.73.04, Plasma 6.6.7, PipeWire 1.6.2:
the rebuilt AppImage passed H.264/H.265 GStreamer NVENC probes, built the
1920x1080 raw-frame SDK encoder, sent real video packets and performed RFI.
No buffer-allocation error appeared in the supplied session excerpt. Client
reported about 3 ms RTT, with 0% residual loss. Displayed FPS, end-to-end latency,
visual quality and AMD-host capture still require direct testing.

## test.2: capability negotiation

The startup list merges FFmpeg and GStreamer codecs into one encoder record
while retaining the original backend string. The Wayland filter then excluded
a family that had actually passed GStreamer validation (observed: only software
H.264 advertised despite successful NVENC H.264/H.265 probes).

Store a separate internal Wayland snapshot from the validated GStreamer list,
and use the same helper before and after startup probing. No change to the
frontend schema, SDK encoder, stream selection, presets or transport.
Conservative: do not advertise AV1 or HEVC solely on the strength of an FFmpeg
or SDK probe; the current Wayland selector still needs a compatible GstEncoder
pair for the advertised codec. A native-only SDK capability expansion requires
separate stream-selection and fallback work, not an optimistic advertisement.
Regression tests cover NVENC with both codecs, H.264-only, VA-API and the
software fallback.

## test.2 hardware confirmation (2026-12-11)

The same NVIDIA host, with original v0.42.0 client, answered
`codecs=["h265", "h264"] encoders=["nvenc", "software"]` in 3 ms.
A live 1080p60-target session sent video, including a switch to 720p and back,
with zero reported residual loss, roughly 3 ms network RTT and no recurring
PipeWire allocation failure. User intentionally disconnected the client.
This confirms advertisement and capture, not the actual selected wire codec,
presented FPS or total input-to-display latency.

## test.3: verification only

Run the four negotiation regression tests on the library target (the test.2
binary filter ran zero tests). CI requires the expected four passes.
Log the codec selection and successfully started Wayland capture backend,
including the native NVENC raw-frame path, on each stream start.
No change to selection, capture, bitrate control or codec presets.

Next hardware checks: same AppImage on both machines; AMD host selftest and
reverse-direction desktop streaming, explicit H.264 and H.265, audio, input,
reconnect, actual client statistics. No system modifications required.
Upstream contribution should be split: desktop capability fix independent of
the packaging changes, and core capture/preset fixes reviewed against the
supported GStreamer versions. Do not submit the Ubuntu-specific overlay as a
general cross-platform compatibility guarantee.
