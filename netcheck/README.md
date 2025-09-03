# netcheck

Rust로 구현된 Python 확장 모듈 예시(Pyo3 + maturin).

## 요구 사항
- Rust (rustup)
- Python 3.12+
- maturin

## 설치/개발 (Editable)
상위 `py-project`에서 이 패키지를 소스 의존성으로 사용합니다. 단독으로 개발 설치하려면:

```bash
# 가상환경 권장
python -m venv .venv
source .venv/bin/activate

pip install maturin
pip install -e .
```

위 명령은 `maturin develop`을 통해 로컬에서 빌드하여 설치합니다.

## 빌드 (wheel 생성)
릴리즈용 wheel 생성:

```bash
maturin build --release
# 생성물: target/wheels/*.whl
```

디버그 빌드(빠른 반복 개발):

```bash
maturin build
```

## 테스트
간단히 Python에서 임포트 테스트:

```bash
python - << 'PY'
import netcheck
print('netcheck version loaded:', getattr(netcheck, '__version__', 'n/a'))
PY
```

또는 상위 `py-project`에서 실제 사용 코드를 실행해 확인하세요.

## 배포
PyPI 배포 예시:

```bash
# 사전 준비: ~/.pypirc 설정
maturin upload --skip-existing target/wheels/*.whl
```

## 문제 해결
- macOS에서 빌드된 `.so`/`.dylib`이 로드되지 않으면 가상환경의 파이썬 버전과 아키텍처를 확인하세요.
- `maturin develop` 실패 시 `rustup show`로 toolchain과 타겟을 확인하고, `cargo clean` 후 재시도하세요.
- 기존 설치가 충돌할 수 있습니다. `pip uninstall netcheck` 후 재설치해 보세요.
