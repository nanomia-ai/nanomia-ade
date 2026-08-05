# 05 작업면 복원 (workspace-restore)

아직 열지 않은 역량. 착수 직전에 split이 이 파일을 같은 번호·이름의 폴더로 승격하고
자식 카드를 만든다.

Destination: 앱을 껐다 켜면 프로젝트·그룹·터미널 분할 배치가 종료 직전과 동일하게 나타난다.
             터미널 프로세스는 새로 시작되고 스크롤백은 비어 있다.
Why:         매번 작업 환경을 다시 짜야 한다면 여러 프로젝트를 한 창에 모은 의미가 없다.

포함 예정: `state.json` 스키마와 `schema_version`, 원자 저장(temp→fsync→rename)과 백업,
           debounce + max wait + 종료 flush, 복원 시 프로젝트별 새 셸 생성, 손상·상위 버전 처리.
