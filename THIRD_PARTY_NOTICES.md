# 제3자 저작물 및 라이선스 고지

이 문서는 한국어 UI를 추가한 비공식 **소스 배포본**의 출처를 설명합니다. 원 프로젝트의 공식 배포본이 아니며, 프로젝트 이름은 출처와 호환 대상을 밝히기 위해 사용합니다.

## hc-tui 및 Herdr — Apache License 2.0

**hc-tui — Copyright 2026 followcat**

기준 소스는 [followcat/hc-tui v0.1.40](https://github.com/followcat/hc-tui/tree/v0.1.40) ([`e49fc63645f30cc9bd3e3ad561d34abf7b5b0590`](https://github.com/followcat/hc-tui/commit/e49fc63645f30cc9bd3e3ad561d34abf7b5b0590))입니다. 이 배포본은 화면과 명령행 문구를 변경하고 언어 선택, 한국어 번역표와 실행 스크립트를 추가했습니다. [Cargo.toml](Cargo.toml)의 `Apache-2.0`은 `hc-proto`, `hc-tui`, `hc-vt`가 공유하는 라이선스입니다.

원본 [LICENSE](LICENSE)와 [NOTICE](NOTICE)는 그대로 보존했습니다. 소스 파일의 출처 주석에는 [herdr](https://github.com/herdrdev/herdr)의 입력 처리와 화면 구성, [herdr-app](https://github.com/herdrdev/herdr-app)의 레이아웃과 작업 트리 처리, [herdr-core](https://github.com/herdrdev/herdr-core)의 프로토콜과 VT 연동 코드 등에서 가져온 부분이 표시되어 있습니다. 재배포 시 Apache License 2.0 제4조에 따라 라이선스 사본과 관련 고지를 전달하고, 수정한 파일에는 변경 사실을 눈에 띄게 표시하세요.

### 한국어 번역표와 공통 키

[번역표](i18n/ko.toml)의 `msg.*` 키 79개와 [대응하는 영어 문구](crates/hc-tui/src/locale/labels.rs)는 uladziislau가 제출한 [herdrdev/herdr PR #6415](https://github.com/herdrdev/herdr/pull/6415)의 [번역표 `56b3bc7`](https://github.com/herdrdev/herdr/blob/56b3bc7a77a23cd2cbd22f845f18b4adaaf98e4d/i18n/translations.toml)와 일치합니다. 해당 리비전의 [라이선스는 Apache-2.0](https://github.com/herdrdev/herdr/blob/56b3bc7a77a23cd2cbd22f845f18b4adaaf98e4d/LICENSE)입니다. 이 배포본에서는 공통 키를 선별해 별도의 한국어 표로 구성했습니다. 참조한 표에는 한국어 번역이 없으며, 한국어 문구와 `hc_tui.*` 항목은 해당 PR에서 제공한 번역이 아닙니다.

### 함께 제공하는 테스트 자료

- [OpenRPC 스키마](crates/hc-proto/tests/fixtures/hc.openrpc.json) — 기준 hc-tui에 포함된 파일을 그대로 가져왔습니다. [원본 설명](crates/hc-proto/tests/fixtures/README.md)은 [herdrdev/herdr-core `c7517808`](https://github.com/herdrdev/herdr-core/blob/c7517808d64f06609e4ecf0db1757005373cc3a3/schema/hc.openrpc.json)을 가리키지만 실제 파일의 `info.version`은 `0.1.21-followcat.1`입니다. JSON 내용을 비교하면 [followcat/herdr-core `v0.1.21-followcat.1`](https://github.com/followcat/herdr-core/blob/b5f511233d636b3a7df2399baaf20a08a597d969/schema/hc.openrpc.json)과 SSH 접속 예시를 중립적인 이름으로 바꾼 설명 두 곳만 다릅니다. 두 참조 소스 모두 Apache-2.0입니다.
- [키보드·마우스 입력 자료](crates/hc-tui/tests/fixtures) — 기준 hc-tui의 `reference-*.json` 14개입니다. 각 파일의 `source_revision`과 [기준 프로젝트의 기록](https://github.com/followcat/hc-tui/blob/e49fc63645f30cc9bd3e3ad561d34abf7b5b0590/docs/parity.md)은 [followcat/herdr `d00953e0`](https://github.com/followcat/herdr/tree/d00953e081389eb5f8ea006896fbf4a17b2f9dfc)에서 얻은 입력 처리 결과임을 밝힙니다.

## Ghostty — MIT License

**Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors**

[`vendor/ghostty`](.gitmodules)는 [ghostty-org/ghostty `1e5cdb865807abc990181efb8ebfa9122955cce2`](https://github.com/ghostty-org/ghostty/tree/1e5cdb865807abc990181efb8ebfa9122955cce2)를 가리키는 Git 서브모듈입니다. 이 저장소에는 서브모듈의 소스 트리 대신 커밋 참조가 들어 있습니다. [hc-vt 빌드 스크립트](crates/hc-vt/build.rs)는 `libghostty-vt`를 빌드해 정적으로 링크합니다.

[마우스 FFI](crates/hc-vt/src/ffi/mouse.rs)의 Apache-2.0 표기는 Rust 변환 코드에 대한 것입니다. 원본 [Ghostty C 헤더](https://github.com/ghostty-org/ghostty/tree/1e5cdb865807abc990181efb8ebfa9122955cce2/include/ghostty/vt/mouse)에는 MIT 라이선스가 적용됩니다. 서브모듈 없이도 읽을 수 있도록 [LICENSE-Ghostty](LICENSE-Ghostty)에 전문을 실었습니다. Ghostty 소프트웨어의 사본이나 상당 부분을 배포할 때는 저작권 및 허가 고지를 함께 제공해야 합니다.

## 별도로 받는 의존성

[Cargo.lock](Cargo.lock)은 crates.io 패키지의 버전과 체크섬을 기록합니다. 이 소스 배포본은 해당 패키지의 소스, Zig 패키지 캐시, 컴파일한 라이브러리나 실행 파일을 포함하지 않습니다. 각 의존성에는 자체 라이선스가 적용됩니다.

의존성 소스나 바이너리를 함께 배포할 때는 실제로 포함한 구성 요소별로 필요한 라이선스와 고지를 별도로 수집하세요. 예를 들어 `foldhash`와 `zlib-rs`는 `Zlib`이며, `unicode-ident`는 `(MIT OR Apache-2.0) AND Unicode-3.0`입니다. 네이티브 코드의 경우 [Ghostty의 Zig 의존성](https://github.com/ghostty-org/ghostty/blob/1e5cdb865807abc990181efb8ebfa9122955cce2/build.zig.zon), [uucode의 추가 고지](https://github.com/jacobsandlund/uucode/tree/9d55524551411b493cca41ca06363625d90aff1e/licenses)와 빌드 옵션별 구성 요소도 확인해야 합니다. 이 문서는 바이너리 배포용 고지 전체를 대신하지 않습니다.
