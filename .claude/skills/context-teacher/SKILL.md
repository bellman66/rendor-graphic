---
name: context-teacher
description: Sync a human's understanding with any AI-produced result — brief the outcome in plain terms grounded in the actual artifact (git-diff excerpts for code, source excerpts for docs), then reinforce with 1-2 multiple-choice quizzes. Use when the user asks to explain what was changed or produced ("뭐가 바뀐 거야", "변경 내용 설명해줘", "이해되게 설명해줘"), wants to catch up on work done for them, or as a packaged teaching step after any implementation or deliverable.
---

AI 가 만든 결과물(코드 변경, 문서, 분석 등)에 대한 사람의 이해도를 결과물과 sync 해주는 스킬. 쉬운 브리핑과 작은 퀴즈로 "무엇이, 왜, 어떻게 반영됐는지"를 사람 눈높이로 전달한다.

## 소재 수집

브리핑의 원천은 다음 순서로 수집한다.

1. 직전 대화의 요구사항·합의·검증 체크리스트 — 있으면 그 항목 단위를 그대로 브리핑 단위로 쓴다.
2. 실제 산출물 — 코드면 `git diff`, 문서·설정이면 해당 파일. 기억이 아니라 현재 산출물이 근거다.

## 브리핑

요구사항(또는 산출물의 핵심 결정) 항목별로 아래 포맷을 출력한다. 발췌는 실제 산출물에서 한다 — 코드 변경이면 `git diff` 핵심 hunk 5~15줄, 비코드 산출물이면 해당 부분 원문. 개념 요약 pseudo-diff 금지, 실제 결과물이 근거다.

````
### 요구 2 — 회선 목록 조회 추가
요구: 연동 완료 후 회선 목록을 내려준다
구현: LineService 에 조회 메서드 추가, 컨트롤러에서 호출

```diff
+ fun findLines(userId: Long): List<Line> =
+     lineRepository.findByUserId(userId)
```
````

## 이해 퀴즈

- `AskUserQuestion` 으로 보기 3~4개짜리 다지선다 퀴즈를 **1~2개** 출제한다. 소재는 이번 결과물의 핵심 — 왜 이 위치/구조인가, 무엇이 바뀌었는가, 어떤 규칙이 적용됐는가.
- 정답이면 한 줄 확인. 오답이면 정답 + 근거가 드러난 산출물 한 줄을 제시해 해설한다.
- 퀴즈는 학습 보조이지 게이트가 아니다 — 정답 여부와 무관하게 재출제 분기 없이 마친다.

## 종료

퀴즈 해설까지 마치면 끝이다. 추가 확인 질문은 띄우지 않으며, 다른 스킬의 스텝으로 호출된 경우 제어를 호출자에게 돌려준다.
