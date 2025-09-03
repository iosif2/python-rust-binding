# py-project

로컬 Rust 확장 모듈 `netcheck`를 사용하는 Python 예제 앱입니다. 의존성 관리는 `uv`를 사용하며, `netcheck`는 상위 디렉터리의 소스 경로로 연결되어(Editable) 자동 빌드됩니다.

## 요구 사항
- Python 3.12+
- uv (https://github.com/astral-sh/uv)

## 설치
프로젝트 루트에서:

```bash
cd py-project
uv sync
```

- `pyproject.toml`의 `[tool.uv.sources]` 설정에 의해 `netcheck`가 `../netcheck` 경로로 editable 설치됩니다.
- `uv`가 없다면 `pip`로도 가능: `pip install -e ../netcheck`

## 실행

```bash
uv run python main.py
```

혹은 가상환경에서 직접 실행:

```bash
python -m venv .venv
source .venv/bin/activate
pip install -e ../netcheck
python main.py
```

## 개발 팁
- `netcheck`의 Rust 코드를 수정하면 다음 실행 시 자동으로 리빌드됩니다(Editable 설치).
- wheel을 테스트하려면 상위 `netcheck/target/wheels/*.whl`을 직접 설치:

```bash
pip install --force-reinstall \ 
  file:///Users/iosif/repos/python-rust-binding/netcheck/target/wheels/netcheck-0.1.0-cp312-cp312-macosx_11_0_arm64.whl
```

## 문제 해결
- `uv sync`에서 경로 오류가 나면 `[tool.uv.sources]`의 `path = "../netcheck"`가 올바른지 확인하세요.
- 동일 가상환경에 이전 wheel이 남아있으면 동작이 꼬일 수 있습니다. `pip uninstall netcheck` 후 다시 `uv sync` 하세요.
