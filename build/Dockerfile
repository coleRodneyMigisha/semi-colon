# Build environment for semi-colon. Ubuntu 22.04 keeps the glibc requirement low,
# so the result runs on more distributions.
FROM ubuntu:22.04
ARG ZED_TAG=v1.31.0
RUN apt-get update && apt-get install -y --no-install-recommends git curl ca-certificates sudo
RUN git clone --depth 1 --branch ${ZED_TAG} https://github.com/zed-industries/zed.git /src
WORKDIR /src
RUN ./script/linux
ENV PATH=/root/.cargo/bin:$PATH
RUN command -v rustup || curl -fsSL https://sh.rustup.rs | sh -s -- -y --default-toolchain none
RUN rustup show active-toolchain || rustup toolchain install
# what script/bundle-linux needs beyond script/linux
RUN apt-get update && apt-get install -y --no-install-recommends lld llvm clang jq gettext-base musl-tools cmake file
ENV LLD=/usr/bin/ld.lld
# webrtc-sys needs Clang 17+ (GCC rejects its headers); 22.04 only ships 15, so use LLVM's own repository
RUN curl -fsSL https://apt.llvm.org/llvm-snapshot.gpg.key -o /etc/apt/trusted.gpg.d/llvm.asc \
 && echo "deb http://apt.llvm.org/jammy/ llvm-toolchain-jammy-18 main" > /etc/apt/sources.list.d/llvm.list \
 && apt-get update && apt-get install -y --no-install-recommends clang-18 lld-18 llvm-18
ENV CC=/usr/bin/clang-18 CXX=/usr/bin/clang++-18 LLD=/usr/bin/ld.lld-18
ENV PATH=/usr/lib/llvm-18/bin:$PATH
