import type { Formatters } from "@open-workspace/intl/format";
import type { SheetTexts } from "./sheet-texts.ts";
import { integer, percent, sheetLayout } from "./sheet-layout.ts";

export function annual(t: SheetTexts["year"], dates: Formatters) {
  const blue = "#154272", wheat = "#e6b45c", sky = "#e6f2f9", oat = "#fff1d4";
  const grid = sheetLayout("2026", blue, [18, 135, 132, 132, 132, 127, 127, 127, 127, 18]);
  const { put, stat, heading, band, table, rowHeight, month, charts } = grid;
  const income = t.income;
  const spent = t.expenses;
  const savings = t.savings;
  const rate = t.rate;
  rowHeight(1, 16);
  rowHeight(2, 50);
  band(2, 2, 2, "2026", wheat, blue, 23);
  band(2, 4, 4, t.title, blue, "#ffffff", 19);
  band(2, 8, 2, "USD    /    01 — 12", sky, blue);
  rowHeight(3, 10);
  stat(4, 2, income, "=SUM(C17:C28)", sky, blue);
  stat(4, 4, spent, "=SUM(D17:D28)", oat, blue);
  stat(4, 6, savings, "=B5-D5", blue, "#ffffff");
  stat(4, 8, rate, '=IFERROR(F5/B5,"")', wheat, blue, percent);
  rowHeight(6, 12);
  band(7, 2, 5, t.monthly, blue);
  band(7, 7, 3, t.breakdown, wheat, blue);
  for (let row = 8; row <= 14; row++) rowHeight(row, 35);
  charts.push(
    { type: "Column", range: "B16:D28", position: "B8", width: 654, height: 243, fields: [1, 2], colors: [blue, wheat], legend: true },
    { type: "Donut", range: "B31:C34", position: "G8", width: 378, height: 243, colors: [blue, wheat, "#65afbd"], legend: true },
  );
  rowHeight(15, 10);
  const categories = [t.housing, t.essentials, t.leisure];
  heading(16, [t.month, income, spent, savings, rate, ...categories], blue);
  const pay = [6300, 6900, 6200, 6400, 7500, 6800, 7300, 7300, 8200, 7900, 8100, 9600];
  const daily = [1820, 1260, 1350, 1680, 1740, 1820, 1570, 1340, 1590, 1390, 1450, 1630];
  const trips = [440, 360, 560, 990, 260, 580, 1050, 860, 440, 640, 460, 1280];
  pay.forEach((value, i) => {
    const r = 17 + i;
    table(r, [month(dates, i), value, `=SUM(G${r}:I${r})`, `=C${r}-D${r}`, `=IFERROR(E${r}/C${r},"")`, 2100, daily[i], trips[i]], "#f5f9fb", {
      4: { fill: oat }, 5: { fill: sky, color: blue, bold: true }, 6: { fill: sky, color: blue, format: percent },
    });
  });
  heading(31, [t.category, spent], blue);
  categories.forEach((label, i) => {
    const col = ["G", "H", "I"][i];
    put(i + 32, 2, label, { fill: sky, align: "left" });
    put(i + 32, 3, `=SUM(${col}17:${col}28)`, { fill: oat, format: integer });
  });
  return grid;
}

export function business(t: SheetTexts["profit"], dates: Formatters) {
  const ink = "#252522", gold = "#f9c626", pale = "#fff4c4", fog = "#f5f5f1";
  const grid = sheetLayout(t.tab, gold, [18, 132, 130, 130, 130, 130, 130, 130, 130, 18]);
  const { put, stat, band, table, heading, rowHeight, month, charts } = grid;
  const income = t.revenue;
  const profit = t.profit;
  const margin = t.margin;
  const costs = t.costs;
  rowHeight(1, 16);
  rowHeight(2, 47);
  band(2, 2, 6, t.title, gold, ink, 20);
  band(2, 8, 2, "2026    /    USD", ink, gold, 13);
  rowHeight(3, 10);
  band(4, 2, 6, t.monthly, ink, gold);
  charts.push({ type: "Area", range: "B14:C26", position: "B5", width: 780, height: 210, colors: ["#c68800"] });
  stat(4, 8, profit, "=SUM(C15:C26)", gold, ink);
  stat(6, 8, margin, '=IFERROR(H5/SUM(D15:D26),"")', ink, "#ffffff", percent);
  stat(8, 8, t.peak, "=MAX(C15:C26)", pale, ink);
  rowHeight(10, 30);
  rowHeight(11, 12);
  band(12, 2, 2, t.year, gold, ink);
  [income, costs, t.payroll].forEach((label, i) => {
    const col = ["D", "E", "F"][i];
    put(12, 4 + i * 2, label, { fill: gold, color: ink, bold: true });
    put(12, 5 + i * 2, `=SUM(${col}15:${col}26)`, { fill: pale, color: ink, bold: true, format: integer });
  });
  rowHeight(13, 10);
  heading(14, [t.month, profit, income, costs, t.payroll, t.rent, t.supplies, margin], ink);
  const sales = [38000, 42000, 49600, 37200, 41600, 50200, 63100, 55200, 57300, 62500, 67700, 77500];
  const goods = [8700, 9600, 11700, 9300, 11200, 9500, 16300, 15500, 14000, 15100, 16800, 19200];
  sales.forEach((value, i) => {
    const r = i + 15;
    table(r, [month(dates, i), `=D${r}-E${r}`, value, `=SUM(F${r}:H${r})`, i < 6 ? 22400 : 26900, 5200, goods[i], `=IFERROR(C${r}/D${r},"")`], fog, {
      3: { fill: pale, color: ink, bold: true }, 5: { fill: "#e8e8df" }, 9: { format: percent, bold: true },
    });
  });
  return grid;
}
