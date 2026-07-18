---
name: grill-design
description: Plan→build→verify loop for Figma design work — designing screens/components from scratch, building from a spec, or reproducing an existing web prototype/artifact pixel-faithfully. Interview scope via grill-me, build in Figma from design-system tokens, then self-verify (and for reproduction, compare screenshots until visually equivalent). Use whenever the user wants to create/build/update a design in Figma, mentions "grill design", wants to transfer/port/이전 a screen into Figma, or says a Figma result "doesn't match / 안 맞는다".
---

Figma 디자인 작업을 인터뷰→구현→검증으로 도는 루프. 새 화면·컴포넌트 설계, 스펙 기반 제작, 기존 웹 화면의 Figma 이전 등 **디자인 산출물 전반**에 쓴다. (grill-loop 의 디자인 특화판이며, grill-me 의 핸드오프 3지선다는 띄우지 않는다 — 아래 전환 게이트가 대체. grill-me 원본 수정 금지.)

## 1단계 — 인터뷰 (plan)

`grill-me` 를 호출해 결정 가지를 확정한다:
- **무엇을**: 만들/이전할 화면·컴포넌트와 범위(상태·변형·반응형 포함).
- **(조건부) 플로우 근거**: 실서비스 화면을 다루면서 UI/UX 플로우 근거가 필요하다고 판단되면, [[context-env-link]] 의 컨텍스트 인덱스(그래프)에서 Screen→Api·상태·정책 플로우를 조회해 인터뷰·설계 근거로 쓴다. 픽셀 재현·순수 비주얼 컴포넌트 작업엔 생략. 리소스가 비활성이면 참조를 포기하고 가진 정보로 진행한다.
- **디자인 시스템 소스**: Figma 파일의 게시 라이브러리·기존 화면 재사용 vs DS 문서/토큰을 변수로 생성. 둘 다면 우선순위. DS 문서/토큰의 기본 정본은 [[context-env-link]] 의 디자인 시스템(색/타이포/컴포넌트 토큰).
- **콘텐츠 충실도**: 실제 텍스트 그대로인지. **사실/라벨 날조 금지.**
- **Figma 반영 위치**: fileKey + 페이지/노드(신규 vs 기존 갱신).
- **(이전 작업일 때)** 소스 URL/아티팩트와, 기준으로 삼는 캡처의 화면 폭.

## 전환 게이트 (인터뷰 → 구현)

결정 트리가 닫히거나 사용자가 "진행" 신호를 주면:
1. 합의를 4~8줄 체크리스트로 압축(검증 기준).
2. `AskUserQuestion`: `합의 내용으로 구현을 진행할까요?` / **구현 진행** · **인터뷰 계속** · **종료**. 이 화면 없이 임의 시작 금지.

## 2단계 — 구현 (build)

1. `harness` 를 1회 로드(행동 지침).
2. `figma-use`(필수) + `figma-generate-design` 을 로드(신규 파일이 필요하면 `figma-create-new-file`).
3. **조건부 — 기존 웹 화면/프로토타입/아티팩트를 Figma 로 이전·재현하는 작업이면**, 본 스킬 기준 상대경로 `references/figma-reproduction-playbook.md` 를 Read 하고 그 캡처·실측·대조 절차를 따른다. (새 화면을 처음부터 설계하거나 텍스트 스펙만으로 만드는 작업엔 불필요 — 로드하지 말 것.)

공통 원칙(이전·신규 공통):
- **토큰 파운데이션 먼저**: DS 색/간격/radius 를 Figma 변수로 만들어 fill/stroke 에 바인딩(하드코딩 금지). 기존 라이브러리 컴포넌트가 있으면 우선 재사용. 토큰 값의 소스는 인터뷰에서 합의한 DS 소스를 따르되, 별도 지정이 없으면 [[context-env-link]] 의 디자인 시스템을 정본으로 한다(비활성이면 참조 포기 후 진행).
- **섹션 단위**로 `use_figma` 호출하고 매 섹션 `get_screenshot` 으로 확인.
- figma-use gotcha(폰트 로드, layoutSizing 순서, solid 버튼 베이스컬러 가드 등)는 playbook 7절 참조.

## 3단계 — 검증 (verify)

`grill-verify` 를 호출해 합의 요약 대비 충족 여부를 점검한다. **이전 작업이면** 판정 기준에 "레퍼런스 캡처 vs Figma 스크린샷 시각 동등"을 포함하고, 어긋난 요소가 보이면 **그 요소만 재측정해 보정 후 재대조**(추측 금지, playbook 8절). 애매/누락은 스코프드 질문으로 해소 후 전환 게이트부터 재진행. 반복 상한 없음.

## 출구

산출물별 충족 여부를 체크리스트로 보고하고 위치(fileKey·페이지·노드 ID)를 남긴다. 임시 캡처/스냅샷 파일은 정리. 커밋/PR 은 범위 밖.
