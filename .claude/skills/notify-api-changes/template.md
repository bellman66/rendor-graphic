# API 변경 명세 Jira 댓글 템플릿

## 전체 구조

```
h2. API 변경 명세 (프론트엔드 전달용)

----

h3. 1. [API 이름]

*Endpoint*: {{[HTTP Method] [URL Path]}}

*Request Body*:
{code:json}
{
  // 전체 Request Body JSON 구조
}
{code}

*추가된 필드*:
||필드||타입||필수||설명||
|fieldName|Type|필수/선택|필드 설명|

----

h3. 2. [다음 API] (해당 시)

...

----

h3. 참고사항

* 참고사항 1
* 참고사항 2
```

---

## 구성 요소별 템플릿

### Endpoint 표기
```
*Endpoint*: {{POST /api/v1/customer/phone-counsels}}
```

### Request Body
```
*Request Body*:
{code:json}
{
  "existingField1": 123,
  "existingField2": "value",
  "newField": "new_value"
}
{code}
```

### Response Body (해당 시)
```
*Response Body*:
{code:json}
{
  "id": 123,
  "newField": "value"
}
{code}
```

### 필드 테이블
```
*추가된 필드*:
||필드||타입||필수||설명||
|fieldName|String?|선택|필드 설명|
|fieldName2|Int|필수|필드 설명|
```

### 참고사항
```
h3. 참고사항

* {{fieldName}} 값이 없는 경우 {{null}} 또는 필드 생략 가능
* 해당 값은 생성 시점에 저장되며 이후 수정 불가
```

---

## 실제 예시

### 단일 필드 추가 예시

```
h2. API 변경 명세 (프론트엔드 전달용)

----

h3. 1. 회원 상담 생성 API

*Endpoint*: {{POST /api/v1/customer/phone-counsels}}

*Request Body*:
{code:json}
{
  "phoneDeviceSn": 123,
  "phonePolicySn": 456,
  "colorSn": 789,
  "customerCarrierType": "SKT",
  "requestJoinType": "NUMBER_TRANSFER",
  "subsidyType": "PUBLIC",
  "installmentMonths": 24,
  "terms": [...],
  "amountPhoneDevice": 1000000,
  "amountPublicSubsidy": 100000,
  "phoneValueAddedServices": [...],
  "deviceSubsidies": [...],
  "phoneCounselInsurance": null,
  "isOtherPerson": false,
  "phoneCounselCreditCheckMatchInfoBody": {...},
  "referrer": "crm_account_123"
}
{code}

*추가된 필드*:
||필드||타입||필수||설명||
|referrer|String?|선택|유치자 CRM 계정 ID (상담사 안내로 유입된 경우)|

----

h3. 참고사항

* {{referrer}} 값이 없는 경우 {{null}} 또는 필드 생략 가능
* 상담 생성 시점에 저장되며 이후 수정 불가
```

### 여러 API 동시 변경 예시

```
h2. API 변경 명세 (프론트엔드 전달용)

----

h3. 1. 회원 상담 생성 API

*Endpoint*: {{POST /api/v1/customer/phone-counsels}}

*Request Body*:
{code:json}
{
  "phoneDeviceSn": 123,
  "phonePolicySn": 456,
  ...
  "referrer": "crm_account_123"
}
{code}

*추가된 필드*:
||필드||타입||필수||설명||
|referrer|String?|선택|유치자 CRM 계정 ID|

----

h3. 2. 비회원 상담 ARS 인증번호 발급 API

*Endpoint*: {{POST /api/v1/phone-counsels/guest/auth-number}}

*Request Body*:
{code:json}
{
  "phoneDeviceSn": 123,
  "phonePolicySn": 456,
  ...
  "referrer": "crm_account_123"
}
{code}

*추가된 필드*:
||필드||타입||필수||설명||
|referrer|String?|선택|유치자 CRM 계정 ID|

----

h3. 참고사항

* 두 API 모두 동일한 {{referrer}} 필드 추가
* 값이 없는 경우 {{null}} 또는 필드 생략 가능
```

### Response 변경 포함 예시

```
h2. API 변경 명세 (프론트엔드 전달용)

----

h3. 1. 상품 상세 조회 API

*Endpoint*: {{GET /api/v1/products/{id}}}

*Response Body*:
{code:json}
{
  "id": 123,
  "name": "iPhone 15",
  "price": 1000000,
  "discountRate": 0.1,
  "finalPrice": 900000
}
{code}

*추가된 필드*:
||필드||타입||필수||설명||
|discountRate|Double|항상|할인율 (0.0 ~ 1.0)|
|finalPrice|Int|항상|최종 가격 (할인 적용)|

----

h3. 참고사항

* {{finalPrice}}는 서버에서 계산된 값
* {{discountRate}}가 0이면 할인 없음
```