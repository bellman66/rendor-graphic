---
name: notify-api-changes
description: API 변경사항을 정리하여 Jira 이슈에 댓글로 전달합니다. 프론트엔드 개발자에게 API 명세를 공유할 때 사용합니다.
---

# Notify API Changes Skill

이 스킬은 백엔드 API 변경사항을 정리하여 Jira 이슈 댓글로 프론트엔드 개발자에게 전달합니다.

## 동작 방식

1. **Jira 이슈 확인**: 전달받은 Jira 이슈 정보를 확인합니다
2. **변경사항 분석**: 현재 세션에서 수행한 API 변경사항을 분석합니다
3. **명세 작성**: API 명세를 정해진 템플릿에 맞춰 작성합니다
4. **Jira 댓글 등록**: 작성한 명세를 Jira 이슈에 댓글로 추가합니다

---

## Template

템플릿 상세 내용은 [template.md](./template.md)를 참조하세요.

---

## Instructions

### 1. Jira 이슈 확인

사용자가 제공한 Jira 이슈 URL 또는 이슈 키를 확인합니다.

```
mcp__mcp-atlassian__jira_get_issue(issue_key="PROJ-123")
```

### 2. API 변경사항 분석

현재 세션에서 수행한 변경사항 중 API 관련 내용을 파악합니다:

- **변경된 Endpoint**: 새로 추가되거나 수정된 API 엔드포인트
- **Request Body 변경**: 추가/수정/삭제된 필드
- **Response Body 변경**: 추가/수정/삭제된 필드
- **Query Parameter 변경**: 추가/수정/삭제된 파라미터

### 3. 명세 작성 규칙

#### 3.1 Endpoint
- HTTP Method와 URL을 명확히 표기
- Jira 마크업 `{{}}` 사용

#### 3.2 Request/Response Body JSON
- 전체 구조를 보여줌
- 기존 필드는 실제 예시값 또는 `[...]`, `{...}` 사용
- 새로 추가된 필드는 명확한 예시값 사용

#### 3.3 필드 테이블
- **필드**: camelCase 필드명
- **타입**: `String`, `Int`, `Boolean`, `List<T>` 등 (nullable은 `?` 표기)
- **필수**: `필수` 또는 `선택`
- **설명**: 간결하고 명확한 설명

#### 3.4 참고사항
- null 처리 방법
- 기본값
- 제약사항
- 프론트엔드에서 알아야 할 정보

### 4. Jira 댓글 등록

```
mcp__mcp-atlassian__jira_add_comment(
  issue_key="PROJ-123",
  comment="[작성한 API 명세]"
)
```

---

## Good Case vs Bad Case

### Endpoint 표기

| Good Case | Bad Case |
|-----------|----------|
| `{{POST /api/v1/customer/phone-counsels}}` | `POST /api/v1/customer/phone-counsels` |
| `{{GET /api/v1/products/{id}}}` | `GET: /api/v1/products/{id}` |

**이유**: Jira에서 `{{}}` 마크업은 코드 스타일로 렌더링되어 가독성이 높아집니다.

---

### Request Body JSON

**Good Case**:
```
{code:json}
{
  "phoneDeviceSn": 123,
  "phonePolicySn": 456,
  "colorSn": 789,
  "customerCarrierType": "SKT",
  "terms": [...],
  "referrer": "crm_account_123"
}
{code}
```

**Bad Case**:
```
{code:json}
{
  "referrer": "crm_account_123"
}
{code}
```

**이유**: 추가된 필드만 보여주면 프론트엔드에서 전체 구조를 파악하기 어렵습니다. 기존 필드도 함께 보여줘야 합니다.

---

### 필드 테이블

**Good Case**:
```
||필드||타입||필수||설명||
|referrer|String?|선택|유치자 CRM 계정 ID (상담사 안내로 유입된 경우)|
```

**Bad Case**:
```
||필드||타입||설명||
|referrer|String|유치자|
```

**이유**:
- 필수/선택 여부가 없으면 프론트에서 validation 처리가 어려움
- nullable 여부(`?`)가 없으면 null 처리 방법을 알 수 없음
- 설명이 너무 짧으면 용도를 이해하기 어려움

---

### 참고사항

**Good Case**:
```
h3. 참고사항

* {{referrer}} 값이 없는 경우 {{null}} 또는 필드 생략 가능
* 상담 생성 시점에 저장되며 이후 수정 불가
```

**Bad Case**:
```
h3. 참고사항

* referrer는 optional입니다
```

**이유**:
- 코드 스타일(`{{}}`)을 사용하면 필드명이 명확히 구분됨
- 구체적인 동작(null 가능, 필드 생략 가능, 수정 불가)을 명시해야 함

---

### 여러 API 변경 시

**Good Case**:
```
h3. 1. 회원 상담 생성 API

*Endpoint*: {{POST /api/v1/customer/phone-counsels}}

...

----

h3. 2. 비회원 상담 ARS 인증번호 발급 API

*Endpoint*: {{POST /api/v1/phone-counsels/guest/auth-number}}

...
```

**Bad Case**:
```
h3. API 변경

*Endpoint*:
- POST /api/v1/customer/phone-counsels
- POST /api/v1/phone-counsels/guest/auth-number

...
```

**이유**: 각 API별로 섹션을 나누어야 Request/Response Body를 개별적으로 설명할 수 있습니다.

---

## 체크리스트

### 내용 확인
- [ ] 변경된 모든 API가 포함됨
- [ ] Endpoint URL이 정확함
- [ ] Request/Response Body 전체 구조 포함
- [ ] 필드 타입이 정확함 (nullable 여부 포함)
- [ ] 필수/선택 여부가 명확함
- [ ] 설명이 충분히 상세함

### 형식 확인
- [ ] Jira 마크업 문법 사용 (`h2.`, `h3.`, `{{}}`, `{code:json}`, `||테이블||`)
- [ ] JSON 예시가 유효한 형식임
- [ ] 테이블 형식이 정확함 (`||`로 구분)
- [ ] 섹션 구분선 사용 (`----`)

### 참고사항
- [ ] null 처리 방법 명시
- [ ] 기본값 명시 (해당 시)
- [ ] 제약사항 명시 (수정 불가 등)

---

## 주의사항

1. **현재 세션 기준**: 현재 세션에서 수행한 변경사항을 기준으로 작성
2. **정확한 타입**: 타입 정보는 실제 코드 기준으로 정확히 작성
3. **Jira 마크업**: Confluence 마크업이 아닌 **Jira 마크업** 사용
   - 제목: `h2.`, `h3.`
   - 코드: `{code:json}...{code}`
   - 인라인 코드: `{{code}}`
   - 테이블: `||헤더||헤더||` + `|값|값|`
   - 구분선: `----`
4. **전체 구조 포함**: 추가된 필드만이 아니라 전체 Body 구조를 보여줌
5. **실제적인 예시값**: 이해를 돕기 위해 실제적인 예시값 사용