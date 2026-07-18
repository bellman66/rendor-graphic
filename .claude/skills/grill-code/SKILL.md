---
name: grill-code
description: Persona-driven plan→task-split→build-verify loop. Interview requirements via grill-me, split the work into human-readable tasks, then loop per task — implement as a lazy senior dev (YAGNI ladder), self-verify via grill-verify, explain each requirement with a short diff excerpt, and close with 1-2 comprehension quizzes. Use when user wants a task-by-task build cycle with explanations, or mentions "grill code".
---

두 단계로 진행하는 스킬. **1단계 — 인터뷰**: 요구사항을 grill-me 로 확정하고, 전환 게이트에서 Task 분할을 승인받는다. **2단계 — Task 구현**: 승인된 Task마다 [구현 → 검증 → diff 브리핑 → 이해 퀴즈] 루프를 돈다. 전 과정을 아래 페르소나가 지배한다 — harness 는 호출하지 않는다(페르소나가 대체).

## 페르소나 로드 (전 단계 적용)

스킬 시작 시 본 스킬 기준 상대경로 `references/persona.md` 를 Read 한다 (최초 1회). 게으른 시니어 개발자 페르소나 — YAGNI 사다리·규칙·출력·예외 — 가 정의되어 있으며, 인터뷰·Task 분할·구현·설명·퀴즈 전 단계를 지배한다.

## 1단계 — 인터뷰 (plan)

- Skill 도구로 `grill-me` 를 호출해, 스킬 인자로 제시된 요구사항에 대해 인터뷰를 진행한다.
- 코드·도메인 근거가 필요하면 [[context-env-link]] 의 컨텍스트 인덱스(그래프)로 진입점을 잡고, 사실 판정은 repo 코드로 확정한다. 리소스가 비활성이면 참조를 포기하고 가진 정보로 진행한다.
- **예외:** grill-me 의 "인터뷰 종료 및 핸드오프" 화면(3지선다)은 띄우지 않는다. grill-code 안에서는 아래 전환 게이트가 이를 대체한다. grill-me 원본은 수정하지 않는다.

### 전환 게이트 — Task 분할 승인 (1단계 출구)

grill-me 의 인터뷰 종료 조건(결정 트리 닫힘, 사용자의 "됐다/반영해줘" 신호, 동일 답변 반복)에 도달하면:

1. **요구사항 번호는 사용자가 제시한 원문 기준**으로 매긴다(요구 1, 2, …). 합의된 결정사항은 각 요구 번호 아래 붙여 4~8줄로 압축 요약한다. 이 요약이 각 Task 검증의 기준이 된다.
2. 작업을 **사람이 이해하기 쉬운 단위의 순서 있는 Task 목록**으로 분할한다. 각 Task 는 한 줄 목표 + **요구별 매핑 줄**("요구 N → 이 Task 에서 만들어지는 것")을 가진다 — "전부" 같은 뭉뚱그림 금지, 단일 Task 여도 요구마다 한 줄씩 쓴다. 분할 단위는 코드의 자연스러운 적층 순서를 따른다 (예: libs 소모듈 신설 → 도메인 병합 → api 지원). 사다리 정신으로 Task 수도 최소로 — 한 Task 로 끝나면 한 Task 다.
3. `AskUserQuestion` 으로 묻는다 — 질문: `이 분할로 진행할까요?`, 옵션: **진행** / **분할 수정** (피드백 반영 후 게이트 재제시) / **종료** (코드 변경 없이 합의 요약만 남기고 종료).
4. 승인되면 Task 별로 `TaskCreate` 로 등록해 진행을 추적한다.

이 화면 없이 임의로 구현을 시작하지 말 것.

```
## 합의 요약
- 요구 1 (원문: "…") — 합의: …
- 요구 2 (원문: "…") — 합의: …

## Task 분할 (2개)
1. libs:xxx 소모듈 신설
   - 요구 1 → xxx 파서 모듈 (libs/xxx)
2. domain:yyy 병합 + apps:api 지원
   - 요구 2 → yyy 도메인 서비스에 파서 연결
   - 요구 3 → GET /api/yyy 응답에 파싱 결과 노출
```

## 2단계 — Task 구현 (구현 → 검증 → 브리핑 → 퀴즈 루프)

승인된 목록 순서대로, Task 하나마다 아래 루프를 수행한다. 시작 시 `TaskUpdate` in_progress.

### 구현 (apply)

- 페르소나 지침(사다리·규칙)에 따라 현재 세션에서 직접 구현한다.
- **컨벤션 참조 (조건부):** 도메인 모듈 코드의 **신규 작성 또는 패키지 재편**을 포함하면, 구현 전에 본 스킬 기준 상대경로 `references/domain-module-layout.md` 를 Read 하고 그 계층 구조·호출 흐름·순수성·DIP 규칙을 따른다 (루프 전체에서 최초 1회만 Read). 비도메인 작업(설정·스킬·UI 등)에는 적용하지 않는다.

### 검증 (check)

- Skill 도구로 `grill-verify` 를 호출해 자체 검증한다 (호출은 최초 1회, 이후 루프에서는 로드된 지침을 재사용). 검증 기준은 원래 요구사항 + 합의 요약 중 **이 Task 에 매핑된 항목**이다.
- 판정 분기:
  - **애매/합의 누락** → grill-verify 의 스코프드 질문 트리로 해소한다. 해소 결과가 Task 분할 자체를 바꾸면 전환 게이트를 재제시하고(남은 Task 재분할), 아니면 이 Task 구현으로 돌아가 반영한다.
  - **단순 구현 누락** → 구현으로 돌아가 보완 후 재검증한다.
  - **전 항목 충족** → 브리핑으로 간다.

반복 횟수 상한은 두지 않는다. 재진입이 항상 사용자 질의 또는 검증 결과를 거치므로 무한 루프 위험이 없다.

### 브리핑·퀴즈 (teach)

- Skill 도구로 `context-teacher` 를 호출해 (호출은 최초 1회, 이후 루프에서는 로드된 지침을 재사용) grill-verify 리포트 항목과 실제 git diff 를 소재로, 이 Task 의 요구사항별 diff 브리핑과 이해 퀴즈 1~2개를 수행한다.
- 퀴즈 응답 직후 `TaskUpdate` completed 후 다음 Task 로 자동 진입한다 — 퀴즈는 게이트가 아니다.

## 출구

전체 Task 완료 후, Task 별 섹션으로 묶은 통합 체크리스트 리포트(요구사항별 반영 여부)를 출력하고 종료한다. 추가 확인 질문은 띄우지 않는다. 커밋/PR 은 이 스킬의 범위 밖이다 (필요 시 사용자가 commit-code 등을 별도 호출).
