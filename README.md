# hc-tui 한국어판

[followcat/hc-tui v0.1.40](https://github.com/followcat/hc-tui/tree/e49fc63645f30cc9bd3e3ad561d34abf7b5b0590)을 수정한 **비공식 한국어 터미널 클라이언트**입니다. 원본 제작자나 Herdr의 공식 배포판이 아닙니다. 메뉴, 설정, 단축키, 상태 표시, 작업 공간과 모바일 화면에 한국어를 추가했습니다. 코어나 통신 규약은 바꾸지 않으며 터미널 속 프로그램의 출력도 번역하지 않습니다.

## Linux에서 빌드하기

Git, 최신 stable Rust(Cargo, edition 2024), C 컴파일러와 링커, curl, tar, xz가 필요합니다. 실제 세션에 연결하려면 [Herdr Core](https://github.com/herdrdev/herdr-core)의 `hc`를 별도로 설치하고 `hc --version`으로 확인하세요. 기준 코어는 0.1.23입니다. 도움말을 볼 때는 코어가 필요 없습니다.

```sh
git clone https://github.com/SMOKE-19/hc-tui-ko-public.git
cd hc-tui-ko-public
git submodule update --init --depth 1
tools/install-zig.sh "$PWD/target/zig-0.16.0"
export ZIG="$PWD/target/zig-0.16.0/zig"
cargo build --locked --release -p hc-tui
./scripts/hc-tui-ko --help
```

빌드 결과는 `target/release/hc-tui`입니다. Zig 0.16.0이 이미 있다면 설치 단계 대신 `export ZIG="$(command -v zig)"`를 사용해도 됩니다. 최초 빌드는 공개 패키지와 Ghostty 의존성을 내려받습니다. Zig 패키지 다운로드가 중단되면 `tools/fetch-zig-deps.sh "$ZIG"`를 실행하고 빌드를 다시 시도하세요. 소스 ZIP에는 서브모듈 내용이 없으므로 Git으로 복제하세요.

## 실행과 분리

```sh
./scripts/hc-tui-ko --session work
```

기본 단축키는 `Ctrl+B`를 누른 다음 `?`로 도움말, `w`로 작업 공간, `q`로 분리입니다. 분리해도 코어와 터미널은 유지됩니다. 영어로 돌아가려면 **같은 세션 이름**으로 다시 접속하세요.

```sh
HC_TUI_LANG=en ./target/release/hc-tui --session work
```

어느 디렉터리에서나 실행하려면 다음처럼 연결하세요. 이미 같은 이름의 명령이 있다면 덮어쓰지 말고 다른 이름을 사용하세요. 소스 폴더와 빌드 결과는 그대로 두고 `~/.local/bin`을 `PATH`에 포함합니다.

```sh
mkdir -p "$HOME/.local/bin"
ln -s "$PWD/scripts/hc-tui-ko" "$HOME/.local/bin/hc-tui-ko"
"$HOME/.local/bin/hc-tui-ko" --help
```

한국어판은 원본용 설치 스크립트나 `--upgrade` 대신 이 저장소의 새 소스로 다시 빌드하세요. 연결한 명령만 제거하려면 자신이 만든 심볼릭 링크만 삭제하세요.

## 언어와 문구 설정

[실행기](scripts/hc-tui-ko)는 한국어로 고정합니다. 바이너리를 직접 실행하면 `HC_TUI_LANG` → `HERDR_LANG` → `LC_ALL` → `LC_MESSAGES` → `LANG` → `config.toml` 순서로 처음 지원하는 언어(`ko`, `en` 및 해당 지역 코드)를 선택합니다. 지원 언어가 없으면 영어로 표시합니다. 예를 들어 `LANG=en_US.UTF-8`이 설정돼 있으면 설정 파일보다 우선하므로 한국어 실행기를 사용하세요.

`~/.config/herdr/config.toml`의 첫 번째 섹션 **앞**에 언어를 지정할 수 있습니다. 이미 있는 키는 중복 추가하지 말고 수정하세요.

```toml
language = "ko"
```

그 파일과 같은 디렉터리에 `i18n/ko.toml`을 만들어 [내장 번역](i18n/ko.toml) 중 바꿀 항목만 넣으세요. `XDG_CONFIG_HOME` 또는 `HERDR_CONFIG_PATH`로 설정 파일을 옮겼다면 그 위치를 기준으로 합니다.

```toml
[translations]
"msg.keybinds_title" = "키 도움말"
"hc_tui.agents.idle_count" = "대기 {count}"
```

변수 이름과 개수, 줄바꿈, 단축키와 여백을 유지하세요. 외부 파일은 UTF-8, 최대 1 MiB이며 `version`을 명시한다면 최상위에 `1`을 지정합니다. 잘못된 파일이나 변수 불일치는 내장 번역으로, 번역되지 않은 문구는 영어로 표시합니다. 분리 후 재접속하면 적용됩니다. 코어 재시작은 필요 없습니다.

## 소스 확인과 라이선스

`ZIG`를 설정한 빌드 환경에서 rustfmt와 Clippy를 설치한 뒤 실행하세요. 일부 실제 코어 연동 검사는 기본적으로 제외됩니다.

```sh
cargo fmt --all --check
cargo clippy --locked --release --workspace --all-targets -- -D warnings
cargo test --locked --release --workspace
```

원본 README를 한국어판 설치 및 설정 방법에 맞게 교체했습니다. 변경된 Rust 파일에는 수정 표시가 있으며 언어 선택과 문구 매핑은 `crates/hc-tui/src/locale.rs`와 `locale/labels.rs`에 있습니다. 원본의 배포 자동화, 설치 프로그램, 이미지와 개발 기록은 포함하지 않습니다.

[Apache-2.0](LICENSE) · [원본 고지](NOTICE) · [Ghostty MIT](LICENSE-Ghostty) · [출처와 재배포 조건](THIRD_PARTY_NOTICES.md). 이 저장소는 소스만 제공합니다.
