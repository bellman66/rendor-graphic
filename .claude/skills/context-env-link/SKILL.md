---
name: context-env-link
description: "기획·구현 컨텍스트 환경 리소스 레지스트리(링크 전용 참조). 컨텍스트 인덱스(neo4j 그래프)·화면 기획 템플릿·디자인 시스템의 위치와 사용법을 한곳에 모아둔다. 직접 트리거하지 말 것 — 다른 스킬/CLAUDE.md 가 [[context-env-link]] 로 링크해 참조한다."
---

# Context Env Link — 컨텍스트 환경 리소스 레지스트리

기획·구현 시 참조하는 외부 환경 리소스의 **위치 + 역할 + 최소 사용법**을 한곳에 모은 링크 전용 파일.
이 파일은 스스로 동작하지 않는다. 다른 스킬/문서가 `[[context-env-link]]` 로 링크해 참조한다.

**필요한 리소스만 골라 참조한다 (고정 순서 아님).** 작업에 따라 쓰임이 다르다 — 코드 진입점·도메인 파악만 필요하면 **그래프만** 서칭하고, 화면 기획 산출물을 내야 하면 **화면 기획 템플릿 + 디자인 시스템**을 함께 반영한다. 셋을 항상 거치는 파이프라인이 아니다.

**가용성 주의**: 각 리소스는 비활성 상태일 수 있다(그래프 미기동, 아티팩트 접근 불가 등). 즉시 접근되지 않으면 해당 리소스 참조를 **그냥 포기하고** 가진 정보로 진행한다 — 접근 실패로 작업을 막거나 재시도에 매달리지 않는다.

## 1. 컨텍스트 인덱스 — neo4j 그래프

- **원격 그래프 (최신본)** — 브라우저 https://graph.ajdlabs.kr/
  - **브라우저 접속 기본값** (첫 화면 기본 Connect URL 이 에러나면 아래 값으로 교체해 입력):
    - Connect URL: `bolt+s://bolt.ajdlabs.kr:443`
    - Authentication type: `Username / Password`
    - Username: `neo4j` · Password: `testpass123` · Database: `neo4j`
  - **프로그램 접근**(드라이버 대신): **HTTP Query API** `POST https://graph.ajdlabs.kr/db/neo4j/query/v2` (basic auth `neo4j`/`testpass123`, `Content-Type: application/json`, body `{"statement":"<cypher>"}`, 결과 `data.fields`/`data.values`).
  - **주의**: raw bolt 드라이버(Python 등 TCP)는 Cloudflare 프록시 때문에 막힘 → 브라우저는 위 `bolt+s`(WebSocket), 코드는 HTTP Query API 를 쓴다.
- **로컬 그래프**: 브라우저 http://localhost:7474 · bolt `bolt://localhost:7687` · user `neo4j` / `NEO4J_PASSWORD`(`.env`·`mcp.json`)
- **역할**: 도메인·화면·API·정책·상태의 **진입점 인덱스**. 코드를 들고 있지 않으므로 최종 근거가 아니라 "어디를 볼지" 좌표를 잡는 용도. **그래프는 가리키고, repo 코드(file:line)가 확정한다.**
- **사용법**: LSP를 우선 활용하며 화면/도메인 좌표를 그래프로 잡고(예: `Screen`→`CALLS`→`Api`, `Policy.body`), 신규/수정·사실 판정은 실제 저장소 코드로 검증한다.

## 2. 화면 기획 템플릿

- **링크**: https://claude.ai/code/artifact/409c73e7-36ba-4c82-b0b2-6c8c083c260a?org=d5581a7b-5dcd-44b9-a387-101f729c6e1d
- **역할**: BO 화면 기획 산출물의 **공통 골격** — 주석 헤더 · 콘텐츠 영역(유형별 교체) · 기능 명세 레일 · FE/BE 구현 영향도(신규/수정/재사용). 채워진 완성본으로 "예시 1(상담 상세)" 포함.
- **사용법**: 골격(`{{ }}` 플레이스홀더)을 복제해 새 화면 기획에 채운다. 콘텐츠 영역만 화면 유형(목록·상세·폼·대시보드)에 맞게 교체하고 프레임은 유지. 막히면 예시 1을 참조.

## 3. 디자인 시스템

- **링크**: https://claude.ai/code/artifact/64e6ef94-4c16-4f07-9725-7390397e8ff0?org=d5581a7b-5dcd-44b9-a387-101f729c6e1d
- **역할**: AJ 플랫폼(모바일 앱 + 백오피스) **시각 토큰/컴포넌트 정본** — 색(Primary #145CE6)·Pretendard·간격·반경·그림자, 앱(`@aj-fe/aj-vue-core`)·BO(`@aj-fe/aj-react-core/B2B`) 컴포넌트.
- **사용법**: 화면 산출물의 색·타이포·컴포넌트는 이 토큰으로 고정한다. 새 색/폰트를 임의 도입하지 않는다.
