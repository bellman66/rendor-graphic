# domain 모듈 레이아웃 컨벤션 — 계층형 DDD (단일 애그리거트)

## 1. 원칙 한 줄

단일 애그리거트(예: `phone_product`)를 **4계층**으로 나눈다. 호출은
**표현 → 응용 → 도메인 서비스 → Repository 포트** 순으로 흐르고, **인프라가 그 포트를 구현**한다(DIP).
**응용은 repository 를 직접 다루지 않는다.** 도메인 `model`·`repository` 는 순수 POJO(import 0)다.

## 2. 패키지 트리

```
com.ajdmobile.domain.phone
├─ application                        # concrete @Service · 도메인 서비스 경유 (CQRS)
│  ├─ PhoneProductQueryService        # getBySn → 도메인 서비스
│  ├─ PhoneProductCommandService      # register → 도메인 서비스
│  ├─ PhoneHistoryCommandService      # record* → 도메인 서비스
│  ├─ command/                        # RegisterPhoneProductCommand (data class)
│  ├─ query/                          # GetPhoneProductQuery (data class)
│  └─ event/                          # [예정] 예) PhoneProductRegistered
├─ domain                             # ◆ 핵심 — model·repository 순수 / service 는 @Service
│  ├─ model/                          # PhoneProduct(root) · PhoneModel(1:1) · PhoneInformation(1:N) + 각 History
│  ├─ service/                        # PhoneProductDomainService · PhoneHistoryDomainService (@Service, repository 경유)
│  ├─ repository/                     # PhoneProductRepository · PhoneHistoryRepository (포트 interface, 순수)
│  ├─ exception/                      # [예정] 예) PhoneErrorCode · PhoneException
│  └─ vo/                             # [예정] 예) PreOrderPeriod · PhoneProductId
└─ infra
   ├─ persistence/
   │  ├─ adapter/                     # *PersistenceAdapter (Repository 포트 구현)
   │  ├─ entity/                      # *Entity ×6 (JPA)
   │  ├─ mapper/                      # *Mapper ×3 (POJO ↔ Entity)
   │  └─ repository/                  # *JpaRepository ×4 (Spring Data)
   ├─ message/                        # [예정] 예) KafkaEventPublisherAdapter
   └─ scheduler/                      # [예정] 예) NotifyPreOrderEndJob
```

`[예정]` = 아직 빈 패키지(사용 예정). `예)` 는 들어갈 예시 클래스명 — 해당 책임이 생기면 이 위치에 둔다.

## 3. 계층별 책임

| 계층 | 패키지 | 책임 | 빈/어노테이션 |
|---|---|---|---|
| 표현 (모듈 밖) | `aj-mobile-api / interfaces` | 웹 진입점. **응용 서비스만 호출** | `@RestController`, `:domain:product` 의존 |
| 응용 | `application` | 유스케이스 조율. **인터페이스 없는 concrete @Service**, 도메인 서비스 경유 | `@Service` (구현 클래스 직접) |
| 응용 | `application/command`·`query` | 입력 DTO | `data class` |
| 도메인 ◆ | `domain/service` | 규칙 + 영속 접근. repository 포트 경유 | `@Service` |
| 도메인 ◆ | `domain/model` | 애그리거트 모델 | **순수 POJO (import 0)** |
| 도메인 ◆ | `domain/repository` | Repository 포트 | **순수 interface** |
| 인프라 | `infra/persistence/adapter` | 도메인 Repository 포트 구현, 도메인↔Entity 변환 | `@Component`/`@Repository` |
| 인프라 | `infra/persistence/entity`·`mapper`·`repository` | JPA Entity / 매퍼 / Spring Data Repository | `@Entity` 등 |

## 4. 불변 규칙 (위반 금지)

1. **호출 흐름** — 응용 → **도메인 서비스** → Repository 포트 ← 인프라 구현.
   **응용은 repository 를 직접 호출하지 않는다.** 반드시 `domain/service` 를 경유한다.
2. **순수성** — `domain/model`·`domain/repository` 는 순수(JPA·Spring import 0).
   `domain/service` 만 `@Service`. JPA Entity 는 `infra/persistence/entity` 에만 존재.
3. **Repository 의존성 역전(DIP)** — 인터페이스는 `domain/repository` 에 정의, 구현은 `infra/persistence/adapter` 가 담당.
4. **애그리거트 루트만 Repository 보유** — 루트(`PhoneProduct`)만 포트를 가진다. 내부 구성요소(`PhoneModel`/`PhoneInformation`)는 **sn 참조가 아니라 객체로 직접 보유**하고, 루트 save 의 cascade 로 함께 영속화. 애그리거트 **외부**(crm 등)만 sn 으로 약결합.
5. **command/query = 데이터 클래스** — 응용 입력은 `data class`(`RegisterPhoneProductCommand`, `GetPhoneProductQuery`).

## 5. application 서비스: 인터페이스 분리하지 않음 (변경 이력)

application 의 유스케이스 서비스(`PhoneProductCommandService`/`QueryService` 등)는
**`~Service` interface + `~ServiceImpl` 로 분리하지 않고 concrete @Service 클래스로 둔다.**
계약/구현 분리가 필요한 도메인 규칙·영속 접근은 `domain/service` 의 `~DomainService` 가 맡는다.
(과거에는 application 에 `~DomainService` 인터페이스를 두고 분리했으나, 위 구조로 정리됨.)
