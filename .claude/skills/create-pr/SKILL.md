---
name: create-pr
description: 변경사항을 커밋하고 Pull Request를 생성합니다. 변경사항을 분석하여 적절한 단위로 커밋을 분리하고, PR 본문을 자동 생성합니다. (project, gitignored)
---

# Create Pull Request Skill

이 스킬은 현재 브랜치의 변경사항을 분석하여 논리적인 단위로 커밋을 생성하고, Bitbucket Pull Request를 생성할 준비를 합니다.
최대한 한글로 작성하되, 필요시 영어를 혼용할 수 있습니다.

## 동작 방식

1. **현재 상태 확인**: 현재 git 상태, 변경사항, 브랜치 정보를 확인합니다
2. **Jira 티켓 확인**: 브랜치명이나 커밋 히스토리에서 Jira 티켓 번호를 추출하고 정보를 조회합니다
3. **변경사항 분석**: 변경사항을 논리적 단위로 분석하여 커밋 그룹을 계획합니다 (필요시)
4. **커밋 생성**: 각 논리적 단위별로 의미있는 커밋 메시지와 함께 커밋을 생성합니다 (변경사항이 있는 경우)
5. **브랜치 푸시**: 원격 저장소에 브랜치를 푸시합니다
6. **PR 정보 생성**: Bitbucket PR 템플릿에 맞춰 본문을 생성하고 PR 생성 URL을 제공합니다 (주의 Master No, Release 최신버전으로)
7. **PR 생성 URL 주의 사항**: URL 제작시 Master 브랜치가 아닌 로컬내 release/* 브랜치 중에 가장 버전이 높은 브랜치로 선택함

## 커밋 자동 분리 가이드라인

변경사항을 다음 기준으로 분리합니다:

- **기능별 분리**: 각 기능이나 컴포넌트별로 커밋을 나눕니다
- **관련 파일 유지**: 서로 관련된 파일 변경사항은 하나의 커밋으로 묶습니다
- **리팩토링 분리**: 리팩토링과 기능 추가는 별도 커밋으로 분리합니다
- **독립적 이해**: 각 커밋은 독립적으로 이해 가능해야 합니다
- **무관한 변경 분리**: 서로 관련 없는 변경사항은 반드시 별도 커밋으로 분리합니다

## Instructions

### 1. 현재 상태 확인

다음 명령어들을 **병렬로** 실행하여 현재 상태를 파악합니다:

```bash
git status
git diff
git log --oneline -10
git branch --show-current
```

확인할 내용:
- 변경된 파일 목록
- 변경 내용의 상세 diff
- 최근 커밋 히스토리
- 현재 브랜치명

### 2. Jira 티켓 확인

브랜치명이나 커밋 히스토리에서 Jira 티켓 번호를 추출합니다:

- **브랜치명 패턴**: `feat/PROJ-123/description`, `fix/PROJ-456-bug-fix` 등
- **커밋 메시지**: `[PROJ-123]`, `PROJ-123:` 등의 패턴
- Jira 티켓 번호가 있으면 MCP 도구로 티켓 정보를 조회합니다:
  ```
  mcp__mcp-atlassian__jira_get_issue(issue_key="PROJ-123")
  ```

### 3. 변경사항 분석 및 커밋 분리

변경된 파일들을 분석하여 논리적 단위로 그룹화합니다.

#### 3.1 분리 기준

다음과 같은 경우 **반드시 별도 커밋**으로 분리합니다:

1. **데이터베이스 스키마 변경** (Flyway migration)
   - Entity 변경과 migration 스크립트는 하나의 커밋으로 묶을 수 있음

2. **도메인 모델 및 매퍼** (Domain layer)
   - Entity, DTO, Mapper 등 관련 파일들을 하나로 묶음

3. **핵심 기능 구현** (Application layer)
   - Service, Command/Query 객체 등

4. **API 엔드포인트** (Interfaces layer)
   - Controller, Request/Response DTO

5. **리팩토링 및 정리**
   - deprecated 필드 제거
   - 코드 정리
   - 이름 변경 등

6. **설정 파일 변경**
   - application.yml, build.gradle 등

7. **테스트 코드**
   - 테스트 코드는 해당 기능과 함께 또는 별도 커밋

#### 3.2 커밋 메시지 형식

Conventional Commits 형식을 따릅니다:

```
<type>: <description>

[optional body]
```

**Type 종류:**
- `feat`: 새로운 기능 추가
- `fix`: 버그 수정
- `refactor`: 코드 리팩토링
- `docs`: 문서 변경
- `test`: 테스트 코드 추가/수정
- `chore`: 빌드 설정, 의존성 업데이트 등
- `style`: 코드 포맷팅, 세미콜론 추가 등

**이모지 사용 (선택사항):**
- ✨ feat
- 🐛 fix
- ♻️ refactor
- 📝 docs
- ✅ test
- 🔧 chore
- 🗃️ database

**한글/영문 혼용:**
- 설명은 한글 또는 영문 모두 가능
- 일관성 있게 작성

**예시:**
```
feat: GroupDeal CarrierInfo, Property 엔티티 및 flyway 추가

공구딜 생성시 통신사별 정보를 받을 수 있도록 Entity와 마이그레이션 스크립트를 추가합니다.
```

```
✨ feat: add carrier-specific information support for GroupDeal

Core feature implementation for supporting carrier information in group deals.
```

### 4. 커밋 생성

분석한 그룹별로 커밋을 생성합니다:

```bash
# 첫 번째 그룹 커밋
git add <files_for_group_1>
git commit -m "커밋 메시지 1"

# 두 번째 그룹 커밋
git add <files_for_group_2>
git commit -m "커밋 메시지 2"

# ... 반복
```

**주의사항:**
- staged 상태를 주의깊게 관리합니다
- 각 커밋 전에 `git status`로 확인합니다
- 커밋 후 `git log --oneline -1`로 검증합니다

### 5. 브랜치 푸시

현재 브랜치를 원격 저장소에 푸시합니다:

```bash
# 원격 브랜치가 없는 경우
git push -u origin <branch-name>

# 이미 원격 브랜치가 있는 경우
git push

# option 추가
git push --no-verify
```

### 6. PR 본문 생성

다음 템플릿을 사용하여 Bitbucket PR 본문을 생성합니다:

```markdown
🔍️ 해결하고자 하는 사항 (Root Cause)

[변경사항의 배경과 해결하고자 하는 문제를 설명합니다]

🔗 Jira / Confluence / Figma / ...

**Jira**

[Jira 티켓이 있는 경우 URL과 요약 정보를 포함]
https://ajnetworks.atlassian.net/browse/PROJ-123

**Confluence**

[관련 Confluence 문서가 있는 경우 URL 포함]

**Figma**

[관련 Figma 디자인이 있는 경우 URL 포함]

✨ 핵심 변경 사항

[생성된 각 커밋을 카테고리별로 그룹화하여 나열합니다]
[각 항목에는 커밋 메시지와 간단한 설명을 포함합니다]

**Database & Performance**
- feat: 데이터베이스 스키마 변경 - 설명

**API Structure**
- refactor: API 구조 개선 - 설명

**Feature Enhancements**
- ✨ feat: 새로운 기능 추가 - 설명

**Code Quality**
- ♻️ refactor: 코드 리팩토링 - 설명
- chore: 설정 파일 업데이트 - 설명
```

**참고**: 실제 PR 템플릿 샘플에서는 섹션 제목에 `##`를 사용하지 않고 이모지만 사용합니다.

#### 6.1 PR 제목 형식

PR 제목은 다음 형식을 따릅니다:

**Jira 티켓이 있는 경우:**
```
[PROJ-123] 기능 설명
```

**Jira 티켓이 없는 경우:**
```
기능 설명
```

**예시:**
- `[LNCP-684] 공구딜 통신사별 정보 지원 추가`
- `[MOB-1102] 상품 상세 정보 API 개선`
- `사용자 프로필 페이지 리팩토링`

### 7. Output 생성

**중요:** Bitbucket을 사용하므로 실제 PR 생성은 웹 인터페이스를 통해 진행합니다. 다음 정보를 사용자에게 제시합니다:

```markdown
===============================================================================
PULL REQUEST READY TO CREATE
===============================================================================

Branch: <source-branch> → <target-branch>
Commits: N commits

PR Title:
[PROJ-123] 기능 설명

PR Description (copy and paste into Bitbucket):
-------------------------------------------------------------------------------
[위 템플릿에 따라 생성된 PR 본문 전체]
-------------------------------------------------------------------------------

CREATE PR HERE:
https://bitbucket.org/<workspace>/<repo>/pull-requests/new?source=<branch>&dest=<target>

===============================================================================
```

사용자가 PR 본문을 쉽게 복사할 수 있도록 임시 파일로도 저장합니다:

```bash
cat > /tmp/pr-body.md <<'EOF'
[PR 본문 내용]
EOF
```

**Bitbucket PR 생성 URL 형식:**
- 워크스페이스와 저장소 이름은 git remote에서 추출
- 예: `https://bitbucket.org/aj-networks/platform-server/pull-requests/new?source=feat/PROJ-123&dest=master`

## Examples

### Example 1: 단일 기능 추가 (커밋 분리 없음)

**시나리오:**
- 간단한 유틸리티 함수 추가
- 관련 테스트 코드만 변경

**변경 파일:**
```
src/main/kotlin/utils/StringUtils.kt (수정)
src/test/kotlin/utils/StringUtilsTest.kt (수정)
```

**생성되는 커밋:**
```
1개 커밋:
- feat: add email validation utility function
```

**PR 제목:**
```
이메일 유효성 검사 유틸리티 함수 추가
```

---

### Example 2: 복잡한 기능 추가 (커밋 자동 분리)

**시나리오:**
- 공구딜 통신사별 정보 지원 기능 추가
- 데이터베이스 스키마 변경
- 도메인 모델, 서비스, API 모두 변경

**변경 파일:**
```
src/main/resources/db/migration/V1_15__add_carrier_info.sql
src/main/kotlin/domain/groupdeal/CarrierInfo.kt (신규)
src/main/kotlin/domain/groupdeal/GroupDealProperty.kt (신규)
src/main/kotlin/domain/groupdeal/GroupDeal.kt (수정)
src/main/kotlin/application/groupdeal/dto/CarrierInfoDto.kt (신규)
src/main/kotlin/application/groupdeal/CarrierInfoMapper.kt (신규)
src/main/kotlin/application/groupdeal/GroupDealService.kt (수정)
src/main/kotlin/interfaces/groupdeal/GroupDealController.kt (수정)
src/main/kotlin/interfaces/groupdeal/rqrs/CreateGroupDealRq.kt (수정)
```

**생성되는 커밋:**
```
4개 커밋:

1. feat: GroupDeal CarrierInfo, Property 엔티티 및 flyway 추가
   - V1_15__add_carrier_info.sql
   - CarrierInfo.kt
   - GroupDealProperty.kt
   - GroupDeal.kt (Entity 수정)

2. feat: Domain 객체 및 전환 Mapper 지원
   - CarrierInfoDto.kt
   - CarrierInfoMapper.kt

3. ✨ feat: add carrier-specific information support for GroupDeal
   - GroupDealService.kt

4. feat: API에 통신사별 정보 요청/응답 추가
   - GroupDealController.kt
   - CreateGroupDealRq.kt
```

**PR 제목:**
```
[LNCP-684] 공구딜 통신사별 정보 지원 추가
```

**PR 본문:**
```markdown
## 🔍️ 해결하고자 하는 사항 (Root Cause)

공구딜 생성시 통신사별(SKT, KT, LGU+) 정보를 받을 수 있도록 지원합니다.

## 🔗 Jira / Confluence / Figma / ...

**Jira**

https://ajnetworks.atlassian.net/browse/LNCP-684

- Summary: 공구딜 통신사별 정보 지원
- Type: Story
- Status: In Progress

## ✨ 핵심 변경 사항

### Database Schema
- feat: GroupDeal CarrierInfo, Property 엔티티 및 flyway 추가

### Domain Models
- feat: Domain 객체 및 전환 Mapper 지원

### Core Features
- ✨ feat: add carrier-specific information support for GroupDeal

### API Changes
- feat: API에 통신사별 정보 요청/응답 추가

## 🧪 테스트 계획

- [ ] 단위 테스트 통과 확인
- [ ] GroupDealServiceTest 실행
- [ ] POST /api/v1/group-deals API 테스트 (통신사별 정보 포함)
- [ ] Swagger 문서 확인
- [ ] 데이터베이스 마이그레이션 정상 동작 확인

## 📝 참고사항

- CarrierInfo는 OneToMany 관계로 설계됨
- 기존 GroupDeal 조회 API는 호환성 유지
```

---

### Example 3: 리팩토리ng + 기능 추가

**시나리오:**
- deprecated 필드 제거
- 새로운 필드 추가

**변경 파일:**
```
src/main/resources/db/migration/V1_16__drop_activation_form_url.sql
src/main/kotlin/domain/groupdeal/GroupDeal.kt (수정)
src/main/kotlin/application/groupdeal/GroupDealService.kt (수정)
```

**생성되는 커밋:**
```
2개 커밋:

1. 🔥 refactor: remove deprecated activationFormUrl field
   - GroupDeal.kt (필드 제거)
   - GroupDealService.kt (관련 로직 제거)

2. 🗃️ refactor: consolidate migration to drop activation_form_url column
   - V1_16__drop_activation_form_url.sql
```

**PR 제목:**
```
[LNCP-685] activationFormUrl 필드 제거
```

---

### Example 4: 여러 무관한 변경사항

**시나리오:**
- 버그 수정
- 테스트 코드 개선
- 문서 업데이트

**변경 파일:**
```
src/main/kotlin/application/order/OrderService.kt (버그 수정)
src/test/kotlin/application/product/ProductServiceTest.kt (개선)
README.md (업데이트)
```

**생성되는 커밋:**
```
3개 커밋:

1. 🐛 fix: 주문 금액 계산 오류 수정
   - OrderService.kt

2. ✅ test: ProductServiceTest 테스트 케이스 추가
   - ProductServiceTest.kt

3. 📝 docs: README 설치 가이드 업데이트
   - README.md
```

**PR 제목:**
```
주문 금액 계산 버그 수정 및 테스트 개선
```

## 체크리스트

PR 생성 전 다음 항목을 확인합니다:

### 커밋
- [ ] 각 커밋이 논리적으로 독립적임
- [ ] 커밋 메시지가 Conventional Commits 형식을 따름
- [ ] 관련 파일들이 적절히 그룹화됨
- [ ] 리팩토링과 기능 추가가 분리됨

### PR 본문
- [ ] Root Cause가 명확히 설명됨
- [ ] Jira 티켓 정보가 포함됨 (해당 시)
- [ ] 모든 커밋이 핵심 변경 사항에 나열됨
- [ ] 테스트 계획이 구체적으로 작성됨
- [ ] 리뷰어를 위한 참고사항 추가됨

### 품질
- [ ] `./gradlew compileKotlin` 성공
- [ ] `./gradlew test` 모든 테스트 통과
- [ ] `./gradlew ktlintCheck` 린트 검사 통과

### 원격 저장소
- [ ] 브랜치가 원격에 푸시됨
- [ ] 최신 main/master와 충돌 없음

## 주의사항

1. **실제 PR 생성 금지**: 이 스킬은 PR 본문만 생성하고, 실제 PR 생성은 사용자가 수동으로 진행합니다
2. **커밋 분리 신중하게**: 너무 많이 쪼개지 않도록 주의합니다 (적정 수준: 1~5개)
3. **원자성 유지**: 각 커밋은 빌드 가능해야 합니다
4. **메시지 일관성**: 프로젝트의 기존 커밋 메시지 스타일을 참고합니다
5. **Jira 티켓**: 브랜치명이나 이전 커밋에서 티켓 번호를 찾습니다
6. **한글/영문**: 팀의 관례를 따릅니다 (기본은 한글 우선)
7. **내용 저장 X**: PR 본문 등을 따로 저장할 필요없이 출력만 합니다

## Bitbucket 관련 참고사항

### PR 생성 프로세스
1. 스킬이 생성한 Bitbucket PR URL을 클릭
2. 브라우저에서 Bitbucket PR 생성 페이지 열림
3. 제목과 설명을 복사하여 붙여넣기
4. 리뷰어 지정 (선택사항)
5. PR 생성 완료

### Bitbucket vs GitHub 차이점
- **Bitbucket**: 웹 UI를 통한 수동 PR 생성 (CLI 미지원)
- **GitHub**: `gh pr create` CLI 명령어로 자동 생성 가능

### 프로젝트 특화 사항
- **저장소**: Bitbucket (https://bitbucket.org/aj-networks/platform-server)
- **메인 브랜치**: master
- **Jira 연동**: MCP 도구로 자동 조회
- **빌드 명령어**: `./gradlew compileKotlin`
- **테스트 명령어**: `./gradlew test`
- **린트**: `./gradlew ktlintCheck`
