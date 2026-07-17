# render-graphic

GPU 없이 픽셀 하나부터 시작해서 단계별(T0 → T10)로 렌더러를 만들어가는 Rust 그래픽스 프로젝트.

각 단계는 `src/t<N>/` 모듈로 분리되며, 이전 단계의 개념 위에 다음 단계를 쌓아 올린다.

## 요구 사항

- Windows (T0은 Win32 API 직접 호출)
- Rust (edition 2024)

## 빌드 & 실행

```bash
cargo run
```

800×600 창이 뜨고 XOR 패턴 애니메이션이 재생된다. 창을 닫으면 종료.

## 프로젝트 구조

```
src/
├── main.rs        # 진입점 — 현재 단계의 run을 호출
└── t0/
    ├── mod.rs
    └── window.rs  # T0: Win32 창 + CPU 프레임버퍼 블릿
```

## 단계

| 단계 | 내용 | 상태 |
|------|------|------|
| T0 | Win32 창 생성 + CPU 프레임버퍼를 `StretchDIBits`로 블릿 | ✅ 완료 |
| T1~ | winit + wgpu 기반 렌더링 (예정) | ⬜ |
| T7~ | OBJ 모델 로딩 (`tobj`) (예정) | ⬜ |
| T10 | Vulkan 직접 호출 (`ash`) (예정) | ⬜ |

### T0: 소프트웨어 프레임버퍼

렌더링의 최소 단위를 이해하는 단계. 프레임워크 없이 다음을 직접 수행한다.

1. **창 생성** — `RegisterClassW` + `CreateWindowExW`
2. **메시지 루프** — `PeekMessageW` 논블로킹 폴링 (게임 루프 방식)
3. **픽셀 계산** — `vec![0u32; W*H]` 프레임버퍼에 `(x ^ y) + t` XOR 패턴을 매 프레임 CPU로 계산
4. **블릿** — `StretchDIBits`로 프레임버퍼를 창에 복사
   - `biHeight`를 음수로 주어 top-down DIB로 해석 (`buf[0]` = 좌상단 픽셀)
   - 픽셀 포맷은 `0x00RRGGBB` 32비트

알려진 한계: 프레임 제한이 없어 CPU 한 코어를 100% 사용한다 (T0 범위에서는 의도된 단순화).

## 의존성

| 크레이트 | 용도 | 사용 단계 |
|----------|------|-----------|
| `windows` | Win32 API 바인딩 | T0만 |
| `winit` | 크로스플랫폼 창/이벤트 | T1~ |
| `wgpu` | GPU 렌더링 API | T1~ |
| `pollster` | async 블로킹 실행 (wgpu 초기화용) | T1~ |
| `bytemuck` | 버텍스 데이터 캐스팅 | T1~ |
| `glam` | 수학 (벡터/행렬) | T1~ |
| `tobj` | OBJ 모델 파서 | T7~ |
| `ash` | Vulkan 바인딩 | T10만 |

## 참고 자료

- [Get Started with Win32](https://learn.microsoft.com/en-us/windows/win32/learnwin32/learn-to-program-for-windows) — 창 생성과 메시지 루프의 원전
- [windows-rs](https://github.com/microsoft/windows-rs) — Rust용 Win32 바인딩 (`crates/samples` 참고)
- [BITMAPINFOHEADER](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/ns-wingdi-bitmapinfoheader) — 음수 높이 = top-down DIB
- [Handmade Hero](https://handmadehero.org/) — 소프트웨어 렌더링 루프의 교과서
