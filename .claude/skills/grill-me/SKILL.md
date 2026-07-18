---
name: grill-me
description: Interview the user relentlessly about a plan or design until reaching shared understanding, resolving each branch of the decision tree. Classifies decisions into known/gray/unknown zones and tracks them until resolved. Use when user wants to stress-test a plan, get grilled on their design, or mentions "grill me".
---

Interview me relentlessly about every aspect of this plan until we reach a shared understanding. Walk down each branch of the design tree, resolving dependencies between decisions one-by-one. For each question, provide your recommended answer.

Ask the questions one at a time.

If a question can be answered by exploring the codebase, explore the codebase instead.

## 결정 트리와 존

인터뷰 시작 시 본 스킬 기준 상대경로 `references/tree.md` 를 Read 한다 (최초 1회). 결정 트리 구조(노드=설계 결정, 부모-자식=의존)·존 정의(known/gray/unknown)·존 맵 출력 규칙·존별 질문 깊이·순회/전파 규칙이 정의되어 있으며, 인터뷰는 그 규칙대로 트리를 세우고 순회한다.

## 인터뷰 종료 및 핸드오프

다음 중 하나면 인터뷰를 종료하고 **반드시** 아래 핸드오프 화면을 제시한다.

- 결정 트리의 모든 가지가 닫히고 모든 존이 해소됨
- 사용자가 "이제 됐다", "반영해줘", "구현해줘", "충분하다" 같은 신호를 줌
- 동일 주제로 같은 답이 반복되어 추가 인터뷰가 무의미함

미해소 존이 남은 채 종료 신호가 오면: 종료 의사는 존중하되, 남은 존 목록을 한 번 보여주고 deferred 마킹 후 진행한다. deferred 존은 핸드오프 컨텍스트 블록에 `DEFERRED:` 줄로 명시한다.

핸드오프는 `AskUserQuestion` 도구로 다음 선택지를 화면에 노출한다.

질문: `설계 정리가 끝났습니다. 다음 단계를 어떻게 진행할까요?`

옵션 (항상 3지선다):
1. **직접 구현** — 합의 내용을 그대로 현재 세션에서 코드로 반영. ([[feedback_orchestrator_overengineering]] 참고: 단순 티켓은 직접 구현이 빠른 경우가 많음).
2. **추천 출력방식** — 인터뷰 내용으로 결과물 유형을 예측해 가장 알맞은 출력방식 하나를 동적으로 제시한다. 고정 매핑 없이 판단 기반으로 고르되, 예시: 기획→Jira 티켓 혹은 Confluence 문서, 디자인→피그마 반영. 라벨은 예측 결과를 담아 구체화한다 — 예: "Jira 티켓으로 정리 (추천)". 예측이 코드라 옵션 1과 겹치면 차선의 비코드 출력방식으로 채운다.
3. **종료** — 코드 변경 없이 인터뷰 결과만 유지하고 종료.

옵션 1 선택 시 현재 세션에서 직접 편집을 시작한다. 옵션 2 선택 시 별도 스킬 위임 없이 현재 세션에서 합의 컨텍스트를 그대로 활용해 해당 산출물을 직접 제작한다 (deferred 존은 `DEFERRED:` 줄 포함, Jira 티켓 키가 있으면 함께). 옵션 3 선택 시 합의 내용(deferred 포함)을 요약 출력 후 종료.

핸드오프 화면 없이 임의로 다음 단계로 넘어가지 말 것.