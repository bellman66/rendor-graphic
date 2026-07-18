# Figma 재현 플레이북 — 캡처·측정·빌드·대조

이 문서는 grill-design 2~4단계의 실전 절차와 함정 모음이다. 순서대로 따르되, 막히면 해당 절을 다시 읽는다.

## 목차
1. 소스 접근 (Playwright / 아티팩트)
2. 뷰포트 고정 (반응형 함정)
3. 풀 캡처 (스크롤 아래 포함)
4. DOM 실측 (열 검출 포함)
5. 콘텐츠 추출 (스펙문서 vs 코딩 UI, 날조 금지)
6. Figma 빌드 (토큰 파운데이션 + 측정값 적용)
7. figma-use gotcha 모음
8. 검증 대조 루프

---

## 1. 소스 접근

- **claude.ai 아티팩트**(`claude.ai/code/artifact/<id>`): 로그인 필요. `WebFetch` 는 본문을 요약해 JS 배열(필터/컬럼 정의)을 못 뽑으니 **측정·콘텐츠 추출엔 Playwright 를 쓴다**.
- Playwright 브라우저는 새 세션이라 미로그인 → `browser_navigate` 시 `claude.ai/login` 으로 튄다. 이때 **사용자에게 "열린 Playwright 브라우저에서 claude.ai 로그인 완료 후 알려달라"** 고 요청하고 재시도.
- 아티팩트 콘텐츠는 **cross-origin iframe**(`*.frame.claudeusercontent.com`)에 렌더된다. 부모에서 `contentDocument` 접근 불가.
  - **측정/추출은 `mcp__plugin_figma_figma__...` 가 아니라 Playwright 로**: `browser_snapshot`(접근성 트리는 iframe 내부까지 캡처) 으로 ref 를 얻고, `browser_evaluate({target:"<ref>", function:(el)=>{...}})` 로 그 요소가 속한 **프레임 컨텍스트에서** DOM 을 순회·측정한다(Playwright 의 elementHandle.evaluate 가 프레임 안에서 실행됨).
- 일반 외부 사이트는 로그인/CSP 에 따라 `generate_figma_design`(픽셀 캡처) 도 가능하나, 본 루프의 핵심은 **측정 기반 재현**이므로 Playwright DOM 측정을 우선한다.

## 2. 뷰포트 고정 (★반응형 함정)

**측정 전에 반드시 `browser_resize` 로 레퍼런스 캡처와 동일한 폭으로 맞춘다.**
- 프로토타입은 보통 반응형이다. 좁은 뷰포트에서 재면 그리드가 3열, 넓으면 5열로 잡힌다. 측정 뷰포트가 사용자가 보는 레퍼런스와 다르면 **열 수·필드폭·카드폭·테이블 가시 컬럼이 전부 틀어진다.**
- 사용자 레퍼런스 스크린샷의 대략 폭을 인터뷰에서 확인하고 그 값(예: 1680)으로 고정한 뒤 측정·캡처·대조를 모두 같은 폭에서 한다.

## 3. 풀 캡처

- 뷰포트 안에 다 안 들어오는 영역(스크롤 아래 테이블 등)은 `browser_take_screenshot({element, target:"<ref>"})` **요소 스크린샷**으로 전체를 잡는다(요소 단위 캡처는 뷰포트 밖도 포함).
- 가로로 넓어 스크롤되는 테이블은 우측 컬럼이 잘릴 수 있다 — 콘텐츠 폭과 테이블 폭을 둘 다 측정해 "원래 가로 스크롤되는 화면"임을 파악하고, Figma 에서도 콘텐츠 clip 으로 동일 동작을 재현한다.

## 4. DOM 실측 (★열 검출)

`browser_evaluate(target=<root ref>, fn)` 으로 한 번에 핵심 치수를 dump. 권장 측정 항목:
- 루트 카드 / body / 사이드바 / 콘텐츠의 `{x,y,w,h}`
- 검색·필드·카드·버튼의 폭·높이·padding·border·radius·gap·폰트·색(`getComputedStyle`)
- 테이블: 전체 폭, `thead` 행 수, 각 `th`/`td` 폭, 행 높이
- **그리드 열 검출**: 필드 요소들의 `y` 좌표로 그룹핑해 줄바꿈을 찾고, 같은 y 의 개수로 "행당 열 수"를 **실측**한다. 절대 눈대중/단일 컨테이너 폭으로 단정하지 말 것.

함정: 라벨에 `▼`/아이콘이 텍스트로 포함되면 `textContent==="필터명"` 매칭이 실패한다. `startsWith`/정규식으로 매칭하거나, 클래스/구조로 필드 박스를 찾는다. 측정한 컨테이너가 진짜 그리드 전체인지 자식 좌표로 검증한다.

큰 출력은 `browser_evaluate({..., filename:"measure.json"})` 로 파일에 저장하고 `jq`/python 으로 읽는다.

## 5. 콘텐츠 추출 (날조 금지)

- 필터명·옵션·테이블 컬럼/행·역할 목록 등 **실제 텍스트는 접근성 스냅샷(`browser_snapshot`)·DOM 에서 그대로 추출**한다. 모달 등 동적 콘텐츠는 해당 UI 를 `browser_click` 으로 열고 스냅샷한다.
- 아티팩트가 **코딩된 UI 가 아니라 기획/스펙 문서**일 수 있다(산문 설명 + 목업). 그 경우 정확한 배열이 애초에 없으니, 사용자에게 사실을 알리고 콘텐츠 출처(실제 화면 캡처/레포 코드/사용자 제공)를 확정한다. 임의 라벨로 채우지 말 것.

## 6. Figma 빌드

- **토큰 파운데이션 먼저**: DS 색을 Figma 변수 컬렉션으로 생성하고 `setBoundVariableForPaint` 로 fill/stroke 바인딩. 간격·radius 도 가능하면 변수화. 기존 파일에 게시 라이브러리/변수가 있으면 그것을 우선 재사용(`search_design_system`/기존 화면 인스펙션).
- **측정값 그대로 적용**: 폭·높이·gap·padding 을 2단계 수치로. wrap 그리드는 **컨테이너 폭을 측정값에 맞추면** 열 수가 자연히 측정대로 나온다(필드 폭 고정 + 컨테이너 폭 → wrap).
- **섹션 단위**로 `use_figma` 호출(한 번에 너무 많이 X). 매 섹션 후 `get_screenshot` 으로 확인.
- 화면 밖 넘침 방지: 프레임/콘텐츠 폭을 측정값으로 두고, 원래 스크롤되는 영역만 clip.

## 7. figma-use gotcha (반드시 준수)

- **폰트**: 텍스트 생성/수정 전 `loadFontAsync` 로 그 family+style 을 모두 await 로딩. 한 스크립트에서 쓰는 모든 스타일(Bold/SemiBold/Medium/Regular 등)을 미리 로드. 누락 시 "unloaded font" 에러(스크립트는 atomic 이라 미반영 → 로드 추가 후 재실행).
- **layoutSizing 순서**: 자식을 `appendChild` 한 **뒤**에 `FILL`/`HUG` 설정. fixed 크기는 `resize()` 후 `counterAxisSizingMode='FIXED'`.
- **solid 버튼 검정 렌더 버그**: `setBoundVariableForPaint` 의 base color 를 `{0,0,0}` 으로 두면 일부 노드가 검정으로 렌더된다. **base color 를 실제 hex 로 주고** 변수 바인딩(예: `{r:0x14/255,g:0x5c/255,b:0xe6/255}` + primary 변수)해 가드.
- **색 0–1 범위**, fills 는 read-only 배열 → 새 배열로 재할당.
- **노드 ID 반환**: 생성/수정 노드 ID 를 매 호출 `return` 해 다음 호출에서 참조.
- **그룹 헤더(rowspan/colspan)**: auto-layout 엔 셀 병합이 없다. "열 유닛"을 가로로 배치하되, 단일 컬럼은 [라벨 세로중앙], 그룹 컬럼은 [상단 그룹라벨 + 하단 sub 셀 행]을 세로로 쌓아 폭=sub 합으로 만든다.

## 8. 검증 대조 루프

- 빌드한 프레임을 `get_screenshot` 으로 받아 레퍼런스 캡처와 **나란히** 본다(둘 다 같은 뷰포트 기준).
- 어긋난 요소를 지목 → **그 요소만 2단계로 돌아가 재측정** → 보정 → 재대조. 전체를 다시 만들지 말 것.
- 사용자가 "안 맞는다"고 하면 어디가 다른지 캡처로 짚고, 추측이 아니라 실측으로 좁힌다.
- 마무리: 레포 루트에 생긴 임시 캡처/스냅샷/측정 파일(`*.png`, `*.md`, `measure*.json`, `.playwright-mcp/`)을 정리한다.
