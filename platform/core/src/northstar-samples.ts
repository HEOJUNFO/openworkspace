import type { StarterPackSample } from "./starter-packs.ts";
import { generatedPackText } from "./starter-pack-text.ts";

// Each row holds account, seats, monthly USD per seat, planned start month and proposed start month.
// Keep the two forecasts in lockstep across languages. The first two rows are the title and column labels.
const renewals = [
  ["Globex", 250, 55, 10, 11],
  ["Initech", 120, 55, 11, 11],
  ["Silverline", 340, 55, 10, 10],
  ["Cedar Works", 200, 55, 11, 11],
  ["Redwood", 90, 55, 12, 12],
  ["Polaris", 300, 55, 10, 10],
  ["Juniper", 220, 55, 11, 11],
  ["Bay Studio", 160, 55, 12, 12],
];

export const forecastFields = {
  title: {
    en: "NORTHSTAR    /    Q4 2026 renewals    ·    USD    /    Try 300 seats in B3",
    "zh-CN": "北辰经纬    /    2026 年第四季度续约    ·    美元    /    试试把 B3 改为 300",
  },
  account: { en: "Account", "zh-CN": "客户" },
  seats: { en: "Seats", "zh-CN": "席位数" },
  price: { en: "USD/mo", "zh-CN": "月单价" },
  planStart: { en: "Plan start", "zh-CN": "原起始月" },
  newStart: { en: "New start", "zh-CN": "新起始月" },
  plan: { en: "Q4 plan", "zh-CN": "原计划" },
  revised: { en: "Q4 revised", "zh-CN": "调整后" },
  deferred: { en: "Deferred", "zh-CN": "递延金额" },
  total: { en: "All accounts", "zh-CN": "客户合计" },
};

function forecast(title: string, headers: string[], total: string) {
  const last = renewals.length + 2;
  const cell = (value: string) => /[",\n]/.test(value) ? '"' + value.replaceAll('"', '""') + '"' : value;
  return [
    cell(title),
    headers.map(cell).join(","),
    ...renewals.map((deal, index) => {
      const row = index + 3;
      return [...deal, `=B${row}*C${row}*(13-D${row})`, `=B${row}*C${row}*(13-E${row})`, `=F${row}-G${row}`].join(",");
    }),
    `${cell(total)},=SUM(B3:B${last}),,,,=SUM(F3:F${last}),=SUM(G3:G${last}),=SUM(H3:H${last})`,
  ].join("\n");
}

export const northstarSamples: readonly StarterPackSample[] = [
  {
    key: "sim-globex-memo",
    kind: "doc",
    title: { en: "Globex · Renewal decision", "zh-CN": "Globex 续约决策备忘录" },
    summary: {
      en: "Compare the order and signed addendum, check the price and prepare a reply to the customer.",
      "zh-CN": "对照订单与签署版补充协议，核对单价，准备客户回函。",
    },
    body: {
      en: `# Globex renewal review

Northstar Meridian  /  Sales & Finance  /  28 Sep 2026

**Hold the October invoice.** Two start dates put $13,750 in question. Ask Legal to confirm which document governs before billing the customer.

## What changed

| Evidence | Start | Q4 billing |
| --- | --- | --- |
| Sales draft | 1 Oct | $41,250 |
| Signed addendum | 1 Nov | $27,500 |

The enterprise rate rises from $40 to $55 per seat per month on 1 October for new orders and renewals. Both dates use the same rate. At 250 seats, the annual value stays at **$165,000**.

## Before the billing run

- 28 Sep · Marcus Chen sends both versions to Legal and checks the 250 seats with Globex.
- 29 Sep · Priya Nair models November in E3. Q4 billings across eight accounts fall from $220,000 to $206,250.
- 30 Sep · Elena Vance records the decision. If the date is unresolved, keep the hold and escalate.

## Customer reply if November is confirmed

We’ve aligned your 250 seats to 1 November. The first invoice covers November and December at $13,750 per month, for a total of $27,500. Please confirm the billing contact.`,
      "zh-CN": `# Globex 续约决策备忘录

北辰经纬科技  /  销售与财务联席评审  /  2026 年 9 月 28 日

**暂缓开具 10 月账单。** 两份文件的生效日期相差一个月，涉及 13,750 美元。请法务书面确认以哪一份为准，再向客户开票。

## 同一笔续约，两种账期

| 依据 | 生效日 | 第四季度账单 |
| --- | --- | --- |
| 销售订单草案 | 10 月 1 日 | 41,250 美元 |
| 已签补充协议 | 11 月 1 日 | 27,500 美元 |

10 月 1 日起，企业版新签和续约单价从每席每月 40 美元调至 55 美元。两种日期都适用新价。按 250 席计算，全年合同额仍为 **165,000 美元**。

## 开票前的三项行动

- 9 月 28 日 · 陈明远将两个版本交法务核对，并向客户确认 250 席的数量。
- 9 月 29 日 · 苏嘉禾在预测表 E3 填入 11。八家客户的季度账单总额从 220,000 降至 206,250 美元。
- 9 月 30 日 · 林清岚记录最终依据。如仍未确认，继续暂停开票并提请复核。

## 确认 11 月生效后，给客户的回函

贵司 250 个席位将于 11 月 1 日续约。首张账单涵盖 11 月和 12 月，每月 13,750 美元，共计 27,500 美元。请确认收票联系人。`,
    },
  },
  {
    key: "sim-globex-forecast",
    kind: "sheet",
    title: { en: "Q4 renewal forecast", "zh-CN": "第四季度续约预测表" },
    summary: {
      en: "Change Globex seats in B3 to 300. Compare the monthly shift in H3 and the eight-account total in H11.",
      "zh-CN": "把 B3 的席位数改为 300，查看 H3 的账期差额和 H11 的八家客户合计。",
    },
    body: generatedPackText(({ text: t }) => {
      const f = forecastFields;
      const columns = [f.account, f.seats, f.price, f.planStart, f.newStart, f.plan, f.revised, f.deferred];
      return forecast(t(f.title), columns.map(field => t(field)), t(f.total));
    }),
  },
  {
    key: "sim-globex-review",
    kind: "slide",
    title: { en: "Globex renewal", "zh-CN": "Globex 续约评审" },
    summary: {
      en: "Start with a vote. Would you send the October invoice today? Keep the answer for the final slide.",
      "zh-CN": "请大家先投票。今天要不要发出 10 月的账单？最后一页再对照大家的选择。",
    },
    body: {
      en: "NORTHSTAR   /   Q4 2026\nCan we bill in October?",
      "zh-CN": "北辰经纬   /   2026 年第四季度\n10 月可以开票吗？",
    },
    additionalSlides: [
      {
        title: { en: "Two dates, one contract", "zh-CN": "两份文件，相差一个月" },
        body: { en: "01 OCT    Sales order draft\n01 NOV    Signed addendum\nWhich date governs billing?", "zh-CN": "10 月 1 日    销售订单草案\n11 月 1 日    已签补充协议\n开票应以哪份文件为准？" },
        notes: { en: "Marcus should send both versions to Legal. The addendum mentions quarterly billing alignment. Confirm whether it overrides the order.", "zh-CN": "请陈明远把两个版本交给法务。补充协议提到了季度账期调整，需要确认它是否取代原订单的生效条款。" },
      },
      {
        title: { en: "$13,750 at stake", "zh-CN": "差额 13,750 美元" },
        body: { en: "250 seats × $55 per month\nOctober start     $41,250 in Q4\nNovember start   $27,500 in Q4", "zh-CN": "250 席 × 每月 55 美元\n10 月生效    季度 41,250 美元\n11 月生效    季度 27,500 美元" },
        notes: { en: "Both dates fall under the new $55 rate. The twelve-month contract is still worth $165,000. Only the billing calendar changes.", "zh-CN": "两个日期都适用 55 美元的新单价。全年合同额仍为 165,000 美元，变化的是开票时间。" },
      },
      {
        title: { en: "The eight-account forecast", "zh-CN": "八家客户的季度预测" },
        body: { en: "Original Q4 plan      $220,000\nWith the addendum   $206,250\nBilling moves out of Q4 by 6.25%", "zh-CN": "原定开票    220,000 美元\n按补充协议    206,250 美元\n第四季度开票额下调 6.25%" },
        notes: { en: "Open the forecast and compare F11 with G11. The other seven accounts have no timing change. H11 isolates the Globex shift.", "zh-CN": "打开预测表，对比 F11 与 G11。其余七家客户的时间没有变化，H11 的差额全部来自 Globex。" },
      },
      {
        title: { en: "What if seats hit 300?", "zh-CN": "如果增至 300 席" },
        body: { en: "Set B3 to 300\nH3 moves to $16,500\nAnother $2,750 shifts", "zh-CN": "把 B3 改为 300\nH3 变为 16,500 美元\n递延金额增加 2,750 美元" },
        notes: { en: "Ask the room to predict the result first. In the sheet change B3, check H3 and H11, then restore B3 to 250 before recording the decision.", "zh-CN": "先让大家口算，再修改预测表 B3，核对 H3 和 H11。记录正式结论前，把 B3 还原为 250。" },
      },
      {
        title: { en: "Hold the invoice", "zh-CN": "暂缓开票" },
        body: { en: "28 SEP    Check the contract\n29 SEP    Update the forecast\n30 SEP    Record the decision", "zh-CN": "9 月 28 日    核对合同\n9 月 29 日    更新预测\n9 月 30 日    记录结论" },
        notes: { en: "Elena records Legal’s written confirmation. Priya releases billing only once the date is resolved. Revisit the opening vote and adapt the customer reply in the memo.", "zh-CN": "林清岚记录法务的书面确认。苏嘉禾在日期明确后再放行开票。回看开场投票，按确认结果调整备忘录中的客户回函。" },
      },
    ],
  },
];
