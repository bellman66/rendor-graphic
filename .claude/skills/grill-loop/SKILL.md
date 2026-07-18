---
name: grill-loop
description: Plan→implement→verify loop. Interview requirements via grill-me, implement under harness guidelines, then self-verify against the agreed requirements; re-enter a scoped interview when gaps or ambiguities are found. Use when user wants a full plan-build-check cycle or mentions "grill loop".
---

요구사항을 인터뷰로 확정하고(grill-me), harness 지침으로 구현한 뒤, 요구사항 충족 여부를 자체 검증하는 루프 스킬. 검증에서 애매한 지점이나 누락이 발견되면 해당 부분에 한정한 질문 트리로 1단계 플로우에 재진입한다.

## 1단계 — 인터뷰 (plan)

- Skill 도구로 `grill-me` 를 호출해, 스킬 인자로 제시된 요구사항에 대해 인터뷰를 진행한다.
- 코드·도메인 근거가 필요하면 [[context-env-link]] 의 컨텍스트 인덱스(그래프)로 진입점을 잡고, 사실 판정은 repo 코드로 확정한다. 리소스가 비활성이면 참조를 포기하고 가진 정보로 진행한다.
- **예외:** grill-me 의 "인터뷰 종료 및 핸드오프" 화면(orchestrator/직접 구현/종료 3지선다)은 띄우지 않는다. grill-loop 안에서는 아래 전환 게이트가 이를 대체한다. grill-me 원본은 수정하지 않는다.

## 전환 게이트 (인터뷰 → 구현)

grill-me 의 인터뷰 종료 조건(결정 트리 닫힘, 사용자의 "됐다/반영해줘" 신호, 동일 답변 반복)에 도달하면:

1. 합의된 결정사항을 4~8줄 체크리스트로 압축 요약한다. 이 요약이 3단계 검증의 기준이 된다.
2. `AskUserQuestion` 으로 다음을 묻는다.
   - 질문: `합의 내용으로 구현을 진행할까요?`
   - 옵션: **구현 진행** / **인터뷰 계속** (추가로 결정할 사항이 남음) / **종료** (코드 변경 없이 합의 요약만 남기고 종료)

이 화면 없이 임의로 구현을 시작하지 말 것.

## 2단계 — 구현 (apply)

- Skill 도구로 `harness` 를 호출해 행동 지침을 로드한 뒤, 현재 세션에서 직접 구현한다.
- harness 호출은 최초 1회만 한다. 루프 재진입 시 지침이 이미 컨텍스트에 있으므로 재호출하지 않는다.
- **컨벤션 참조 (조건부):** 코드 작업 & 도메인 모듈 코드의 **신규 작성 또는 패키지 재편**을 포함하면, 구현 전에 본 스킬 기준 상대경로 `references/domain-module-layout.md` 를 Read 하고 그 계층 구조·호출 흐름·순수성·DIP 규칙을 따른다. 비도메인 작업(설정·스킬·UI 등)에는 적용하지 않는다.

## 3단계 — 검증 (check)

- Skill 도구로 `grill-verify` 를 호출해 자체 검증을 수행한다. 검증 기준은 스킬 호출 시 제시된 원래 요구사항 + 전환 게이트의 합의 요약이다.
- grill-verify 의 판정에 따라 분기한다.
  - **애매/합의 누락** → grill-verify 의 스코프드 질문 트리로 해소한 뒤, 전환 게이트부터 다시 진행한다.
  - **단순 구현 누락** → 2단계로 돌아가 보완한 뒤 재검증한다.
  - **전 항목 충족** → 출구로 간다.

반복 횟수 상한은 두지 않는다. 재진입이 항상 사용자 질의 또는 검증 결과를 거치므로 무한 루프 위험이 없다.

## 출구

요구사항별 반영 여부를 체크리스트 리포트로 출력하고 종료한다. 추가 확인 질문은 띄우지 않는다. 커밋/PR 은 이 스킬의 범위 밖이다 (필요 시 사용자가 commit-code 등을 별도 호출).
