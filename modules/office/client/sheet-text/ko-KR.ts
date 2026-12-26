import type { SheetTexts } from "../sheet-texts.ts";

export default {
  target: {
    target: "목표", actual: "실적", attainment: "달성률", variance: "차이", north: "북부", central: "중부", south: "남부",
    title: "매출 실적", monthly: "01    /    월별 매출과 목표 비교", regions: "02    /    지역별 매출 비중",
    hint: "아래에 목표와 지역별 매출을 입력하세요.", month: "월",
  },
  cashflow: {
    settled: "정산 완료", forecast: "예측", opening: "기초 잔액", closing: "기말 잔액", title: "현금 흐름   /   2026년",
    projection: "USD   ·   6개월 예측", june: "6월 말 잔액", december: "12월 말 예상 잔액", lowest: "최저 예상 잔액",
    monthEnd: "월말 보유 현금", hint: "아래에서 입금과 지출을 수정하세요. 7월부터 12월까지는 추정치를 사용합니다. I15에 기초 잔액을 입력하세요.", month: "월",
    receipts: "입금", payroll: "급여", operating: "운영비", net: "순현금 흐름", basis: "구분",
  },
  year: {
    income: "수입", expenses: "지출", savings: "저축", rate: "저축률", title: "연간 가계부", monthly: "월별 수입과 지출",
    breakdown: "지출 구성", housing: "주거비", essentials: "생활필수품", leisure: "여가비", month: "월", category: "항목",
  },
  profit: {
    tab: "손익", revenue: "매출", profit: "이익", margin: "이익률", costs: "총비용", title: "스튜디오 운영 예산", monthly: "월별 이익",
    peak: "월간 최대 이익", year: "연간 합계", payroll: "급여", month: "월", rent: "임대료", supplies: "소모품",
  },
  ads: {
    budget: "예산", spend: "광고비", orders: "주문 수", revenue: "매출", title: "광고 캠페인 실적", quarter: "3분기   /   USD",
    roas: "광고비 대비 매출", costs: "01    /    예산과 광고비", byChannel: "02    /    채널별 주문 수", channel: "채널",
    clicks: "클릭 수", perOrder: "주문당 비용", search: "검색", social: "소셜 미디어", display: "디스플레이 광고", video: "동영상",
    creators: "크리에이터", email: "이메일", referrals: "추천", events: "이벤트",
  },
  funnel: {
    visits: "방문 수", cart: "장바구니 담기", checkout: "결제 진행", orders: "주문 수", rate: "전환율", revenue: "매출",
    title: "스토어 전환율", period: "14일   /   USD", dailyRevenue: "일별 매출", dailyRate: "일별 전환율", basket: "평균 주문액",
    calculation: "전환율 = 주문 수 ÷ 방문 수", day: "일",
  },
  aging: {
    balance: "미수 잔액", overdue: "연체 금액", title: "매출 채권   /   USD", asOf: "기준일", overThirty: "30일 초과",
    overNinety: "90일 초과", byClient: "고객별 미수금", byAge: "경과 기간별 잔액", client: "고객", invoice: "청구서 번호",
    billed: "청구액", paid: "수금액", due: "납기일", daysLate: "연체 일수", collected: "회수율", age: "경과 일수", current: "기한 내",
  },
  hiring: {
    tab: "3분기", applications: "지원", screened: "서류 통과", interviewed: "면접 완료", offers: "채용 제안", accepted: "제안 수락",
    offerRate: "제안율", acceptance: "수락률", title: "채용 진행 현황", quarter: "2026년 3분기", candidates: "단계별 지원자 수",
    hires: "경로별 채용 인원", channel: "채용 경로", referrals: "직원 추천", careers: "채용 페이지", campus: "대학 채용",
    agencies: "채용 대행사", boards: "구인 사이트", social: "소셜 미디어", events: "채용 행사",
  },
  event: {
    budget: "예산", actual: "실제 비용", remaining: "잔액", title: "가을 장터   /   행사 예산", hint: "USD   ·   수량과 단가 수정",
    breakdown: "지출 내역", comparison: "예산과 실제 비용", attendance: "예상 참석 인원", perGuest: "참석자당 실제 비용", category: "항목",
    units: "수량", price: "단가", share: "비중", used: "사용률", venue: "장소", catering: "식음료", lighting: "조명",
    signage: "안내판", security: "보안", print: "인쇄", transport: "운송",
  },
  reconcile: {
    planned: "계획액", paid: "지급액", variance: "차이", title: "월별 지급 내역 대조", unmatched: "불일치 항목 수",
    plan: "01    /    지급 계획", payments: "02    /    지급 내역", category: "항목", planShare: "계획 비중",
    actualShare: "실제 비중", reference: "전표 번호", check: "확인", rent: "임대료", software: "소프트웨어", transport: "교통비",
    supplies: "소모품", travel: "출장비", insurance: "보험료", legend: "✓ 금액 일치     ≠ 지급액을 영수증과 대조하세요",
  },
  wallet: {
    income: "수입", expenses: "지출", savings: "저축", title: "내 돈의 쓰임새", remaining: "미배정 금액", breakdown: "월별 배분",
    goals: "저축 목표", emergency: "비상금", travel: "여행", education: "교육",
    progressHeader: "목적   /   저축액   /   목표   /   진행률", amount: "금액", saved: "저축액", target: "목표",
    progress: "진행률", salary: "급여", contract: "계약 수입", interest: "이자", housing: "주거비", food: "식비",
    transport: "교통비", utilities: "공과금", insurance: "보험료", leisure: "여가비", fitness: "운동",
    hint: "도넛 차트는 지출, 저축 및 잔액을 보여 줍니다. 잔액이 음수이면 계획한 금액이 수입보다 많습니다.", category: "항목",
  },
  inventory: {
    journal: "리넨 노트", planner: "주간 플래너", cards: "카드 세트", markers: "마커 세트", mat: "책상 매트", case: "필통",
    tabs: "색인 탭", ruler: "황동 자", ink: "만년필 잉크", tape: "종이 테이프",
  },
  stock: {
    onHand: "현재 재고", value: "재고 금액", received: "입고량", shipped: "출고량", title: "창고 현황", movement: "상품별 입출고 수량",
    quantityFormula: "기말 재고 = 기초 재고 + 입고량 − 출고량", valueFormula: "재고 금액 = 기말 재고 × 단위 원가", product: "상품",
    opening: "기초 재고", cost: "단위 원가", sellThrough: "판매율",
  },
  reorder: {
    quantity: "주문 수량", days: "잔여 일수", reorder: "재주문 필요", title: "재주문 관리", extra: "추가 확보 일수", needed: "추가 필요 수량",
    empty: "품절", orderUsd: "주문 금액   /   USD",
    hint: "목표 재고 = 일일 수요 × (조달 일수 + 추가 일수). 빈칸은 미확인, 0은 재고나 수요가 없음을 뜻합니다.", product: "상품", onHand: "현재 재고",
    daily: "일일 수요", lead: "조달 일수", cost: "단위 원가", value: "주문 금액",
  },
  buildcost: {
    estimate: "견적액", actual: "실제 비용", remaining: "잔액", used: "사용률", title: "인테리어 공사비 관리",
    phase: "1단계   /   USD", byTrade: "공종별 견적액과 실제 비용", byType: "유형별 실제 비용", materials: "자재", labor: "인건비",
    equipment: "장비", overBudget: "견적 초과 공종 수", trade: "공종", setup: "현장 준비", flooring: "바닥", partitions: "칸막이",
    electrical: "전기", plumbing: "배관", joinery: "목공", painting: "도장", lighting: "조명", finishing: "마감",
  },
  timeline: {
    tab: "1주~12주", owner: "담당자", progress: "진행률", title: "출시 일정", hint: "시작 주와 소요 기간을 입력하면 일정표에 반영됩니다.",
    discovery: "사전 조사", scope: "범위 설정", userFlows: "사용자 흐름", prototype: "시제품", study: "사용성 조사",
    design: "시각 디자인", ui: "인터페이스", services: "서비스", integration: "통합 테스트", pilot: "시범 운영", rollout: "배포",
    review: "검토", define: "01    /    정의", build: "02    /    개발", release: "03    /    출시", task: "작업",
    start: "시작 주", weeks: "주 수", completed: "완료한 작업", average: "평균 진행률",
  },
  shifts: {
    tab: "7일", rest: "휴무", early: "오전", midday: "주간", late: "저녁", title: "팀 근무표", week: "주 시작일", codes: "근무 코드",
    hint: "아래 근무표에 위 코드를 입력하세요. 근무 1회는 8시간으로 계산합니다.", member: "팀원", hours: "근무 시간",
    roster: "여기에서 근무 수정   /   0 휴무   1 오전   2 주간   3 저녁",
  },
  matrix: {
    now: "즉시 실행", schedule: "일정 지정", delegate: "위임", reconsider: "재검토", title: "작업 우선순위",
    hint: "중요도와 긴급 여부에 해당하면 1, 아니면 0을 입력하세요.", task: "작업", important: "중요", urgent: "긴급", key: "키",
    payment: "결제 흐름 수정", summer: "여름 기획안 준비", meeting: "회의실 예약", themes: "새 색상 테마 테스트", quote: "공급업체 견적 확인",
    mentoring: "멘토링 계획", guests: "참석자 명단 갱신", plants: "사무실 화분 재배치", launch: "출시 문구 승인", goals: "분기 목표 검토",
    badges: "행사 명찰 확인", survey: "다음 설문 계획", summary: "각 사분면에 해당하는 작업을 최대 7개까지 표시합니다. 개수에는 해당 작업이 모두 포함됩니다.",
  },
  editorial: {
    title: "편집 일정표", byChannel: "채널별 게시물", blog: "블로그", social: "소셜 미디어", video: "동영상", email: "이메일",
    scheduled: "예약됨", hint: "G2에서 월을 설정하세요. 날짜 아래 숫자는 예약된 게시물 수입니다. 오른쪽의 채널 이름을 사용하세요.", day: "날짜",
    channel: "채널", story: "주제", owner: "담당자", format: "형식", stage: "단계", studio: "스튜디오의 일주일",
    tour: "60초 스튜디오 투어", materials: "지역 소재 고르기", team: "팀에서 보낸 편지", sketch: "스케치부터 진열대까지",
    reuse: "상자를 재활용하는 세 가지 방법", makers: "제작자 소개", collection: "새 컬렉션 안내", article: "기사", gallery: "갤러리",
    clip: "짧은 영상", letter: "편지", published: "게시됨", review: "검토 중", draft: "초안",
  },
  meetings: {
    tab: "2주", booked: "회의 시간", available: "가용 시간", meetings: "회의 수", title: "일정 현황", current: "이번 주",
    next: "다음 주", schedule: "일별 일정   /   시간", daily: "일별 회의 수", day: "날짜", hours: "근무 시간", away: "부재",
    focus: "집중 시간", rate: "회의 비율", hint: "가용 시간에서 휴가, 회의, 집중 시간을 제외합니다. 산호색은 일정이 근무 시간을 초과하는 날입니다.",
  },
  pulse: {
    tab: "14일", energy: "활력", mood: "기분", sleep: "수면 시간", title: "하루 기록", hint: "활력과 기분을 1~5점으로 평가하세요",
    averageEnergy: "평균 활력", averageMood: "평균 기분", averageSleep: "평균 수면 시간", summary: "2주 요약",
    scores: "기분 점수별 일수", day: "날짜", moment: "기억에 남는 순간", walk: "출근 전에 강변을 걸었다.", draft: "점심 전에 초안을 완성했다.",
    dinner: "친구들과 저녁을 먹었다.", reading: "휴대폰을 내려놓고 한 시간 동안 책을 읽었다.",
  },
} satisfies SheetTexts;
