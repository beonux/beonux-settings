# The Rust targets are built first, by the OSS-Fuzz builder for Rust, in the way it builds a project of its own.
# ClusterFuzzLite then builds the Python targets (Atheris) and takes the finished Rust ones with them, so one job
# runs all. Both images are pinned by digest.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:6dcc9747714999670c3e4d03fdbd598f39161f6a3dc7424d694e1ea8c097d8f2 AS rust
COPY . $SRC/beonux-settings
COPY .clusterfuzzlite/build-rust.sh $SRC/build.sh
WORKDIR $SRC/beonux-settings
RUN FUZZING_LANGUAGE=rust compile

FROM gcr.io/oss-fuzz-base/base-builder-python@sha256:30ece0bc85d3fb059d89931e509c5e3b367434de2fa69a23d83eed61e44fe6f6
COPY . $SRC/beonux-settings
COPY --from=rust /rust-targets /rust-targets
WORKDIR $SRC/beonux-settings
COPY .clusterfuzzlite/build.sh $SRC/
