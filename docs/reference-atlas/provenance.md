# Provenance and Licensing

참조 저장소의 설계에서 배우는 것과 코드를 가져오는 것은 서로 다른 행위다.

## 고정 라이선스

| source | license | 확인 위치 |
|---|---|---|
| herdr | Apache-2.0 | `../../references/herdr/LICENSE` |
| orca | MIT | `../../references/orca/LICENSE` |

경로는 nanomia-ade 저장소 루트 기준이다. 잠금 메타데이터의 단일 출처는
`sources.lock.yaml`이며, 실제 사용 전에는 잠금된 checkout의 라이선스 파일도 확인한다.

## 아이디어와 코드

- **아이디어/패턴:** 동작 원리, 경계, 흐름, 트레이드오프를 이해한 뒤 nanomia-ade에
  독립적으로 구현할 수 있다. evidence card로 어떤 source에서 아이디어를 얻었는지 남긴다.
- **복제/파생 코드:** 표현, 구조, 제어 흐름, 테스트, 주석을 실질적으로 옮기거나 가까이
  변형한 코드는 복제/파생으로 취급한다. 적용 전에 라이선스 의무와 provenance를 검토한다.
- 라이선스/provenance 검토 없이 참조 저장소의 코드를 그대로 복사하지 않는다.
- `idea` 재사용은 dossier evidence card의 source/sha/path/tool/verified_on으로 추적한다.
- `copied` 또는 `derived` 구현은 별도 검토 기록에 source, 잠금 `sha`, 원본 `path:line`, license,
  변경 범위, 검토자를 남긴다. dossier마다 license/SHA 메타데이터를 복제하지 않는다.
- 라이선스가 허용하더라도 저작권 고지, NOTICE, 재배포 조건 등 적용 의무를 별도로 확인한다.
