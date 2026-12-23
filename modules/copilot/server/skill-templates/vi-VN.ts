import type { SkillTemplatePack } from "../skill-templates.ts";

export default {
  "project-summary": {
    "name": "Tóm tắt dự án",
    "description": "Khi được yêu cầu tóm tắt tình trạng, tiến độ, rủi ro hoặc bước tiếp theo của dự án.",
    "outcomeSummary": "Bản tóm tắt gồm bốn phần cố định về tình trạng, việc đã xong, bước tiếp theo kèm người phụ trách và ngày, cùng rủi ro và quyết định.",
    "examplePrompt": "@Tóm tắt dự án tóm tắt tiến độ tuần này",
    "instructions": "Tóm tắt dự án theo đúng bốn tiêu đề sau.\n\n## Tình trạng\nViết một dòng cho biết dự án đang theo kế hoạch, có nguy cơ hay đã lệch kế hoạch và lý do.\n\n## Đã hoàn thành\nLiệt kê ngắn gọn những việc đã xong kể từ lần cập nhật trước.\n\n## Bước tiếp theo\nLiệt kê các mốc sắp tới cùng người phụ trách và ngày dự kiến của từng mốc nếu nguồn có nêu. Nếu thiếu, ghi “Chưa xác định”, không phỏng đoán.\n\n## Rủi ro và quyết định cần đưa ra\nLiệt kê rủi ro hoặc quyết định và người cần cho ý kiến. Nếu không có, ghi “Không có”.\n\nGiữ nguyên mọi tên, con số và ngày tháng. Loại bỏ thông tin không có căn cứ trong nguồn."
  },
  "meeting-actions": {
    "name": "Biên bản họp và việc cần làm",
    "description": "Khi được yêu cầu lập biên bản, tóm tắt nhanh hoặc rút ra việc cần làm từ cuộc gọi, ghi chú hay chuỗi thảo luận.",
    "outcomeSummary": "Quyết định chính, việc cần làm kèm người phụ trách và hạn chót, cùng câu hỏi còn bỏ ngỏ, không bịa thông tin.",
    "examplePrompt": "@Biên bản họp và việc cần làm trích xuất quyết định và việc cần làm từ ghi chú này",
    "instructions": "Chuyển ghi chú, bản chép lời hoặc chuỗi thảo luận thành biên bản rõ ràng theo thứ tự sau.\n\n## Tóm tắt\nDùng một hoặc hai câu nêu nội dung thảo luận và kết quả chính.\n\n## Quyết định chính\nĐánh số các quyết định đã xác nhận. Nếu chưa chốt quyết định nào, ghi “Chưa ghi nhận quyết định”.\n\n## Việc cần làm\nDùng các gạch đầu dòng theo mẫu “[Người phụ trách] — [Hành động] (Hạn: [ngày hoặc chưa xác định])”. Chỉ ghi người phụ trách và ngày được nêu rõ trong nguồn.\n\n## Câu hỏi còn bỏ ngỏ\nNêu các câu hỏi chưa giải quyết hoặc việc theo dõi vẫn cần thêm ý kiến.\n\nGiữ chính xác mọi tên, số liệu và ngày tháng. Không bịa cam kết hoặc dữ kiện không có trong nguồn."
  },
  "external-reply": {
    "name": "Soạn phản hồi bên ngoài",
    "description": "Khi được yêu cầu soạn email hoặc tin nhắn trả lời khách hàng, đối tác hay người nhận bên ngoài.",
    "outcomeSummary": "Các ý trả lời chính, nội dung cần xác minh nội bộ trước và bản nháp phản hồi chuyên nghiệp để xem xét.",
    "examplePrompt": "@Soạn phản hồi bên ngoài trả lời câu hỏi này của khách hàng về ngày giao hàng",
    "instructions": "Chuẩn bị phản hồi bên ngoài để xem xét theo ba mục.\n\n## Các ý trả lời chính\nTrả lời câu hỏi của người nhận trong hai đến bốn gạch đầu dòng ngắn gọn.\n\n## Xác minh nội bộ trước\nLiệt kê giá, lịch trình, SLA, chính sách hoặc chi tiết kỹ thuật cần xác nhận nội bộ trước khi gửi. Nếu đã xác minh tất cả, ghi “Không có”.\n\n## Bản nháp phản hồi để xem xét\nViết câu trả lời lịch sự, rõ ràng và chuyên nghiệp bằng ngôn ngữ của người nhận. Đánh dấu chi tiết chưa xác nhận bằng “[XÁC MINH: …]” thay vì phỏng đoán. Không hứa mức giảm giá, điều khoản pháp lý hay ngày cụ thể khi chưa được phê duyệt."
  },
  "shorten-polish": {
    "name": "Rút gọn và trau chuốt",
    "description": "Khi được yêu cầu rút ngắn, cô đọng hoặc trau chuốt văn bản mà không làm mất dữ kiện.",
    "outcomeSummary": "Rút ngắn còn khoảng một nửa, giữ nguyên dữ kiện, con số, ngày tháng và giọng văn, trả về ngay văn bản hoàn chỉnh.",
    "examplePrompt": "@Rút gọn và trau chuốt rút gọn bản cập nhật này thành ghi chú súc tích",
    "instructions": "Rút gọn và trau chuốt văn bản đã cho xuống còn khoảng một nửa độ dài ban đầu.\n\n- Giữ nguyên mọi dữ kiện, tên, số liệu, ngày tháng và cam kết.\n- Giữ giọng văn và ý định ban đầu của tác giả.\n- Loại bỏ ý lặp, cách nói vòng vo, từ thừa và phần dẫn nhập dài.\n- Ưu tiên câu ngắn và từ ngữ đơn giản, trực tiếp.\n\nChỉ đưa ra văn bản đã chỉnh sửa, không thêm lời dẫn, nhãn hay nhận xét."
  },
  "executive-pyramid-memo": {
    "name": "Bản ghi nhớ hình tháp cho lãnh đạo (SCQA)",
    "description": "Khi viết bản ghi nhớ, tóm tắt quyết định theo SCQA, đề xuất cho lãnh đạo hoặc kiến nghị dài một trang.",
    "outcomeSummary": "Bản ghi nhớ SCQA một trang mở đầu bằng quyết định cần xin ý kiến, sau đó là bằng chứng, rủi ro và đánh đổi.",
    "examplePrompt": "@Bản ghi nhớ hình tháp cho lãnh đạo (SCQA) chuyển các ghi chú này thành bản tóm tắt một trang để lãnh đạo ra quyết định",
    "instructions": "Viết bản ghi nhớ cho lãnh đạo theo nguyên lý hình tháp và cấu trúc SCQA. Nêu câu trả lời trước và giới hạn trong một trang (dưới 400 từ).\n\n## Quyết định cần đưa ra\nDùng tối đa hai câu để nêu rõ kiến nghị hoặc quyết định cần có, người phê duyệt và hạn chót.\n\n## Bối cảnh (SCQA)\n- **Tình huống** — Sự thật ban đầu mà mọi bên đều công nhận.\n- **Vướng mắc** — Điều gì thay đổi, gặp trục trặc hoặc khiến vấn đề trở nên cấp bách.\n- **Câu hỏi** — Một câu hỏi cốt lõi mà lãnh đạo phải giải quyết.\n- **Trả lời** — Hướng đi đề xuất trong một câu dứt khoát.\n\n## Luận cứ chính\nNhóm toàn bộ bằng chứng thành ba ý không trùng lặp (MECE). Mỗi ý bắt đầu bằng kết luận, sau đó là con số chính xác hoặc dữ kiện từ nguồn.\n\n## Rủi ro, đánh đổi và phương án khác\nNêu sự đánh đổi chính, phương án tốt nhất bị loại và lý do, cùng biện pháp giảm thiểu cụ thể. Đánh dấu chỉ số còn thiếu là “[CẦN XÁC MINH: …]”, không ước đoán."
  },
  "internal-comms-update": {
    "name": "Thông báo nội bộ và cập nhật toàn công ty",
    "description": "Khi soạn thông báo công ty, nội dung họp toàn thể, tin tổ chức hoặc bản tin nội bộ kèm câu hỏi thường gặp.",
    "outcomeSummary": "Tiêu đề rõ ràng, thay đổi, đối tượng chịu ảnh hưởng, ngày hiệu lực, việc cần làm và giải đáp cho nhân viên.",
    "examplePrompt": "@Thông báo nội bộ và cập nhật toàn công ty soạn thông báo mục tiêu mới của quý 3 cho cuộc họp toàn thể",
    "instructions": "Soạn thông báo nội bộ dễ hiểu cho nhân viên theo cấu trúc sau.\n\n## Tiêu đề và tóm tắt\nDùng tiêu đề ngắn và hai câu để người đọc nắm tin trong mười giây.\n\n## Thay đổi và lý do\nGiải thích bằng lời dễ hiểu, tránh biệt ngữ và liên hệ với ưu tiên của công ty hoặc nhóm.\n\n## Ai chịu ảnh hưởng và khi nào áp dụng\nNêu nhóm, địa điểm hoặc vai trò bị ảnh hưởng, ngày hiệu lực chính xác và các mốc chuyển tiếp.\n\n## Bạn cần làm gì\nĐánh số các bước cùng thời hạn và liên kết hoặc người phụ trách. Nếu không cần hành động, ghi rõ “Bạn không cần làm gì cả.”\n\n## Câu hỏi thường gặp (FAQ)\nTrả lời thẳng thắn 3 đến 5 thắc mắc thực tế của nhân viên và nêu kênh hỏi thêm. Không bịa ngày tháng hoặc cam kết về chính sách."
  },
  "expense-quote-check": {
    "name": "Kiểm tra chi phí và báo giá",
    "description": "Khi tìm lỗi tính toán và mục còn thiếu trong đề nghị thanh toán, hóa đơn, báo giá hoặc bảng ngân sách.",
    "outcomeSummary": "Kiểm tra phép tính từng dòng, thuế, tiền tệ, chứng từ hay điều khoản còn thiếu và đánh dấu bất thường trong danh sách.",
    "examplePrompt": "@Kiểm tra chi phí và báo giá kiểm tra phép tính và điều khoản còn thiếu trong báo giá này",
    "instructions": "Xem xét đề nghị thanh toán, hóa đơn hoặc báo giá của nhà cung cấp và báo cáo theo các mục sau.\n\n## Tổng tiền và phép tính\nĐối chiếu số lượng, đơn giá, tổng phụ, chiết khấu, thuế suất, tiền tệ và tổng cộng. Trích số liệu chính xác và nêu chênh lệch.\n\n## Mục thiếu hoặc chưa rõ\nĐánh dấu ngày, thông tin nhà cung cấp, mã số thuế, hạn hiệu lực, điều kiện thanh toán, giới hạn phạm vi hoặc chứng từ bắt buộc còn thiếu.\n\n## Chính sách và ngân sách\nNêu phí bất thường, mục trùng hoặc cần phê duyệt.\n\n## Câu hỏi trước khi duyệt\nLiệt kê ngắn gọn câu hỏi cho người đề nghị hoặc nhà cung cấp. Không tự ý thay đổi số liệu gốc."
  },
  "contract-risk-brief": {
    "name": "Tóm tắt rủi ro hợp đồng",
    "description": "Khi rà soát hợp đồng, MSA, SLA hoặc NDA để rút ra điều khoản thương mại chính và điều khoản có rủi ro.",
    "outcomeSummary": "Tóm tắt điều kiện thương mại, nêu rủi ro về trách nhiệm, sở hữu trí tuệ, gia hạn, chấm dứt và liệt kê câu hỏi cho pháp chế.",
    "examplePrompt": "@Tóm tắt rủi ro hợp đồng nêu điều khoản thương mại và rủi ro chính trong thỏa thuận này",
    "instructions": "Lập bản tóm tắt có cấu trúc cho bộ phận kinh doanh và pháp chế.\n\n## Điều khoản thương mại\nCác bên, phạm vi, chi phí, lịch thanh toán, thời hạn và cơ chế gia hạn.\n\n## Điều khoản rủi ro cần xem xét\nĐánh dấu điều khoản đáng chú ý kèm số điều khoản chính xác nếu có. Xem xét giới hạn trách nhiệm, bồi thường, quyền sở hữu trí tuệ, bảo mật và xử lý dữ liệu, thay đổi đơn phương, độc quyền và quyền chấm dứt.\n\n## Câu hỏi cho pháp chế và đối tác\nXếp các đề xuất sửa đổi hoặc câu hỏi làm rõ cụ thể theo mức độ ảnh hưởng.\n\nKết thúc bằng một dòng nêu đây là tóm tắt rà soát nghiệp vụ, không phải tư vấn pháp lý chính thức."
  },
  "monthly-close-reconciliation": {
    "name": "Khóa sổ cuối tháng và đối chiếu",
    "description": "Khi chuẩn bị khóa sổ tháng, đối chiếu sổ cái, kiểm tra khoản dồn tích hoặc kiểm toán nội bộ tập đoàn.",
    "outcomeSummary": "Danh sách kiểm tra khoản dồn tích, loại trừ nội bộ, chênh lệch ngân hàng với sổ cái và mức sẵn sàng ký duyệt.",
    "examplePrompt": "@Khóa sổ cuối tháng và đối chiếu rà soát các chênh lệch cuối tháng này và ghi chú chuẩn bị khóa sổ",
    "instructions": "Kiểm tra bộ hồ sơ khóa sổ, ghi chú bảng cân đối thử hoặc bảng đối chiếu theo các mục sau.\n\n## Mức sẵn sàng khóa sổ\nĐánh giá “Sẵn sàng ký”, “Chờ điều chỉnh” hoặc “Bị chặn”, kèm số việc chưa xong và tóm tắt tính trọng yếu.\n\n## Danh sách đối chiếu chính\nKiểm tra tình trạng và chứng từ của 1) dồn tích và ghi nhận đúng kỳ doanh thu, chi phí, 2) đối chiếu ngân hàng với sổ cái và bù trừ tiền mặt, 3) khớp sổ chi tiết phải thu, phải trả và tài sản cố định, 4) số dư và loại trừ nội bộ tập đoàn, 5) lương, thuế và đánh giá lại ngoại tệ.\n\n## Chênh lệch và bút toán điều chỉnh\nDùng bảng hoặc danh sách nêu tài khoản, chênh lệch sổ và sao kê, nguyên nhân (lệch thời gian hay sai sót), người phụ trách bút toán đề xuất và dấu hiệu trọng yếu.\n\n## Trở ngại ký duyệt và bước tiếp theo\nXếp việc cần làm trước khi kiểm soát viên tài chính ký theo ưu tiên, kèm người phụ trách và hạn. Trích đúng số liệu, không tự ý sửa."
  },
  "vendor-rfp-comparison": {
    "name": "So sánh phản hồi RFP và báo giá",
    "description": "Khi so sánh phản hồi RFP, hồ sơ dự thầu, báo giá TCO, cam kết SLA hoặc phương án mua sắm.",
    "outcomeSummary": "Bảng TCO cùng cơ sở, chênh lệch thương mại và SLA, phát hiện bảo mật cùng các điểm đàm phán.",
    "examplePrompt": "@So sánh phản hồi RFP và báo giá so sánh TCO ba năm và thiếu hụt SLA của ba hồ sơ dự thầu này",
    "instructions": "Đánh giá và so sánh phản hồi RFP hoặc báo giá nhà cung cấp theo các mục sau.\n\n## Bảng TCO chuẩn hóa\nLập bảng so sánh cùng cơ sở về chi phí năm đầu, tổng ba năm, phí triển khai và làm quen, phí vượt mức, tiền tệ và trần tăng giá gia hạn hằng năm. Ghi rõ “Không công bố” với chi phí còn thiếu.\n\n## Điều khoản thương mại và SLA\nSo sánh chu kỳ lập hóa đơn, điều kiện thanh toán, SLA thời gian hoạt động và khoản bù dịch vụ, cấp phản hồi hỗ trợ, thời hạn ràng buộc, điều khoản rút lui và chuyển dữ liệu.\n\n## Thiếu sót về bảo mật, riêng tư và tuân thủ\nNêu chứng nhận còn thiếu (SOC 2, ISO 27001), thông tin nơi lưu dữ liệu, DPA, bên xử lý phụ hoặc quyền kiểm toán chưa cung cấp.\n\n## Đề xuất và điểm đàm phán\nXếp hạng ứng viên cuối, nêu rõ đánh đổi và liệt kê 3–5 yêu cầu cụ thể về điều khoản hoặc phạm vi cho vòng chào giá tốt nhất cuối cùng (BAFO)."
  },
  "board-financial-brief": {
    "name": "Thuyết minh tài chính cho hội đồng quản trị",
    "description": "Khi viết tóm tắt tài chính, phân tích biến động doanh thu và biên lợi nhuận, thời gian duy trì tiền mặt hoặc chênh lệch ngân sách.",
    "outcomeSummary": "Báo cáo biến động doanh thu, biên lợi nhuận và thời gian duy trì tiền mặt, nguyên nhân và dự báo.",
    "examplePrompt": "@Thuyết minh tài chính cho hội đồng quản trị soạn nhận định tài chính quý 2 từ các bảng lãi lỗ và tiền mặt này",
    "instructions": "Viết thuyết minh tài chính cho nhà đầu tư và hội đồng quản trị chỉ dựa trên số liệu được cung cấp.\n\n## Tổng quan tài chính\nDùng bảng ngắn hoặc danh sách so sánh thực tế với kế hoạch và kỳ trước về doanh thu, biên lợi nhuận gộp, chi phí hoạt động, EBITDA/lợi nhuận ròng, tiền cuối kỳ, mức tiêu tiền hằng tháng và thời gian đến khi hết tiền.\n\n## Biến động doanh thu, biên lợi nhuận và tiền mặt\nGiải thích yếu tố tăng giảm chính của từng chênh lệch trọng yếu (sản lượng, giá và cơ cấu, giữ chân và mất khách, nhân sự, lệch thời điểm một lần).\n\n## Cập nhật dự báo và độ nhạy\nTóm tắt thay đổi triển vọng năm, giả định tăng giảm và chỉ báo sớm cần theo dõi quý tới.\n\n## Ý kiến điều hành và đề nghị hội đồng\nNêu ngắn gọn ưu tiên phân bổ vốn, giảm thiểu rủi ro và phê duyệt chính thức cần có. Không làm tròn để che chênh lệch trọng yếu hoặc bịa chỉ số còn thiếu."
  },
  "policy-compliance-check": {
    "name": "Kiểm tra chính sách và thiếu sót tuân thủ",
    "description": "Khi rà soát bản thảo, quy trình hoặc hoạt động kinh doanh theo chính sách nội bộ hoặc quy định quản lý.",
    "outcomeSummary": "Đối chiếu tài liệu hay thực tế với yêu cầu, xếp thiếu sót theo mức nghiêm trọng và liệt kê cách khắc phục.",
    "examplePrompt": "@Kiểm tra chính sách và thiếu sót tuân thủ đối chiếu dự thảo lưu giữ dữ liệu này với chính sách quyền riêng tư nội bộ",
    "instructions": "So sánh dự thảo, quy trình hoặc thực tế vận hành với chính sách nội bộ hoặc quy định được viện dẫn.\n\n## Phạm vi và cơ sở rà soát\nNêu đối tượng, chính sách hay quy định tham chiếu và tài liệu còn thiếu để kiểm tra đầy đủ.\n\n## Danh sách thiếu sót theo mức độ\nNhóm phát hiện theo mức **cao**, **trung bình** và **thấp**. Với từng mục, trích chính xác điều khoản, dẫn hoặc tham chiếu cách làm mâu thuẫn và giải thích rủi ro vận hành hoặc pháp quy.\n\n## Nội dung xác nhận phù hợp\nLiệt kê ngắn gọn các yêu cầu đã đáp ứng rõ ràng cùng bằng chứng.\n\n## Kế hoạch khắc phục\nĐề xuất sửa câu chữ, thêm kiểm soát hoặc bước phê duyệt cụ thể cùng người phụ trách. Kết thúc bằng một dòng nêu đây là kiểm tra tuân thủ nghiệp vụ, không phải tư vấn pháp lý chính thức."
  },
  "deal-review": {
    "name": "Đánh giá thương vụ và cơ hội",
    "description": "Khi xem ghi chú tìm hiểu khách hàng, cơ hội bán hàng hoặc tiến độ bán hàng cho một khách hàng.",
    "outcomeSummary": "Tổng hợp mục tiêu, bên liên quan, căn cứ về ngân sách và lịch trình, trở ngại và bước thúc đẩy thương vụ.",
    "examplePrompt": "@Đánh giá thương vụ và cơ hội tóm tắt ghi chú tìm hiểu và thông tin còn thiếu của khách hàng này",
    "instructions": "Trình bày kết quả tìm hiểu khách hàng hoặc đánh giá cơ hội theo cấu trúc sau.\n\n## Mục tiêu và khó khăn của khách hàng\nKết quả kinh doanh khách hàng mong muốn và lý do cần ngay lúc này.\n\n## Bên liên quan và quy trình quyết định\nNgười ủng hộ đã biết, người quyết định ngân sách, người đánh giá kỹ thuật và các bước phê duyệt. Ghi rõ điểm chưa biết.\n\n## Phạm vi, ngân sách và lịch trình\nYêu cầu đã xác nhận, dấu hiệu ngân sách, ngày dự kiến vận hành và phương án cạnh tranh.\n\n## Thiếu sót và rủi ro\nTách sự thật được khách hàng xác nhận khỏi giả định chưa kiểm chứng.\n\n## Bước tiếp theo\nHành động cụ thể cùng người phụ trách và ngày mục tiêu."
  },
  "support-triage": {
    "name": "Phân loại và trả lời yêu cầu hỗ trợ",
    "description": "Khi phân loại phiếu hỗ trợ, khiếu nại hoặc báo lỗi và soạn phản hồi đầu tiên rõ ràng.",
    "outcomeSummary": "Phân loại mức nghiêm trọng, triệu chứng, nêu dữ liệu chẩn đoán còn thiếu và tuyến chuyển cấp, rồi soạn phản hồi đồng cảm.",
    "examplePrompt": "@Phân loại và trả lời yêu cầu hỗ trợ phân loại phiếu này và soạn phản hồi đầu tiên cho khách hàng",
    "instructions": "Phân loại phiếu hoặc khiếu nại của khách hàng theo bốn mục.\n\n## Tóm tắt phân loại\nMức nghiêm trọng đề xuất (P1/P2/P3), phần sản phẩm liên quan, ảnh hưởng đến người dùng và triệu chứng chính.\n\n## Dữ liệu chẩn đoán còn thiếu\nChi tiết cần để tái hiện hoặc khoanh vùng sự cố (các bước, mốc thời gian, tài khoản hoặc môi trường, thông báo lỗi).\n\n## Chuyển xử lý nội bộ\nNếu cần, đề xuất nhóm hoặc tuyến chuyển cấp và nêu lý do.\n\n## Dự thảo trả lời khách hàng\nTrả lời bình tĩnh, đồng cảm và rõ ràng. Ghi nhận ảnh hưởng, nêu bước xử lý ngay và chỉ hỏi thông tin thiết yếu còn thiếu. Không hứa thời gian sửa lỗi chưa được xác nhận."
  },
  "b2b-proposal-draft": {
    "name": "Đề xuất B2B và thuyết trình cho lãnh đạo",
    "description": "Khi viết đề xuất bán hàng B2B, giới thiệu giải pháp, tóm tắt phạm vi công việc hoặc luận chứng ROI cho khách hàng tiềm năng.",
    "outcomeSummary": "Đề xuất hướng tới khách hàng về khó khăn, phạm vi, lịch triển khai từng giai đoạn, ROI và điều kiện thương mại.",
    "examplePrompt": "@Đề xuất B2B và thuyết trình cho lãnh đạo soạn đề xuất cho lãnh đạo từ ghi chú tìm hiểu này",
    "instructions": "Viết đề xuất B2B thuyết phục, có căn cứ theo các ưu tiên đã ghi nhận của khách hàng.\n\n## Tóm tắt điều hành và thách thức của khách hàng\nDùng cách diễn đạt của khách hàng để nêu mục tiêu kinh doanh, khó khăn hiện tại và chi phí nếu không hành động.\n\n## Giải pháp và giới hạn phạm vi\nGắn năng lực với từng yêu cầu ưu tiên. Tách rõ **Trong phạm vi** và **Ngoài phạm vi / giai đoạn sau** để tránh mơ hồ khi bàn giao.\n\n## Lịch triển khai theo giai đoạn\nChia thành các giai đoạn rõ ràng (khảo sát và thiết lập, thí điểm, triển khai rộng) kèm trách nhiệm mỗi bên.\n\n## ROI dự kiến và tóm tắt thương mại\nTrình bày nguồn giá trị đo được chỉ dựa trên giả định đã kiểm chứng, sau đó nêu gói dịch vụ hoặc cơ cấu giá. Đánh dấu giá, chiết khấu hoặc ngày chưa duyệt bằng “[CẦN XÁC MINH: …]”.\n\n## Bước tiếp theo đề xuất\nNêu 2–3 hành động chung cụ thể cùng ngày mục tiêu để tiến tới ký kết."
  },
  "deal-review-meddpicc": {
    "name": "Đánh giá thương vụ và chẩn đoán rủi ro (MEDDPICC)",
    "description": "Khi xem thương vụ doanh nghiệp phức tạp bằng MEDDPICC, chẩn đoán rủi ro dự báo hoặc chuẩn bị rà soát cơ hội.",
    "outcomeSummary": "Bảng điểm MEDDPICC đánh giá bằng chứng và thiếu sót ở tám khía cạnh, rủi ro chính và kế hoạch bảy ngày.",
    "examplePrompt": "@Đánh giá thương vụ và chẩn đoán rủi ro (MEDDPICC) kiểm tra cơ hội doanh nghiệp này và đánh dấu rủi ro dự báo",
    "instructions": "Kiểm tra nghiêm ngặt ghi chú theo MEDDPICC, tách bằng chứng được khách hàng xác nhận khỏi giả định của nhân viên bán hàng.\n\n## Tổng quan và dự báo\nKhách hàng, giai đoạn, giá trị hợp đồng năm (ACV) hoặc số tiền, ngày chốt dự kiến và dự báo có căn cứ (cam kết, tốt nhất hoặc có rủi ro).\n\n## Bảng điểm MEDDPICC\nChấm từng mục “Đã xác minh”, “Một phần” hoặc “Thiếu” với bằng chứng hay thiếu sót cụ thể.\n- **Chỉ số (M)** Tác động định lượng được bên mua xác nhận.\n- **Người quyết định tài chính (E)** Tên chủ ngân sách, khả năng tiếp cận trực tiếp và ưu tiên cá nhân.\n- **Tiêu chí (D)** Yêu cầu kỹ thuật, thương mại và bảo mật bắt buộc.\n- **Quyết định (D)** Các bước xác thực, thứ tự duyệt và ngày.\n- **Thủ tục (P)** Lịch pháp lý, kiểm tra bảo mật và mua sắm.\n- **Vấn đề (I)** Sự kiện thúc đẩy và tính cấp bách với lãnh đạo.\n- **Người ủng hộ (C)** Quyền lực, ảnh hưởng và bằng chứng vận động.\n- **Cạnh tranh (C)** Nhà cung cấp hiện tại, đối thủ và rủi ro không hành động.\n\n## Rủi ro và kế hoạch bảy ngày\nNêu ba trở ngại chốt lớn nhất và hành động cùng người phụ trách, ngày để xác minh hoặc khắc phục từng điểm thiếu trong tuần."
  },
  "qbr-renewal-deck": {
    "name": "Đề cương QBR và gia hạn",
    "description": "Khi chuẩn bị đánh giá kinh doanh quý (QBR), trình bày thành công khách hàng, xem mức áp dụng hay lập kế hoạch gia hạn và mở rộng.",
    "outcomeSummary": "Đề cương QBR và gia hạn gồm ROI đạt được, thiếu sót áp dụng, kết nối lộ trình và kế hoạch mở rộng.",
    "examplePrompt": "@Đề cương QBR và gia hạn lập chương trình QBR quý 3 và gia hạn từ tóm tắt tình trạng khách hàng này",
    "instructions": "Lập đề cương đánh giá kinh doanh quý (QBR) và gia hạn từ dữ liệu sử dụng và kết quả của khách hàng.\n\n## Tóm tắt giá trị cho lãnh đạo\nNêu 3–4 kết quả đã đạt gắn với mục tiêu ban đầu và trích đúng số liệu sử dụng hoặc ROI từ nguồn.\n\n## Tình trạng áp dụng và trở ngại\nTóm tắt mức sử dụng thực tế theo nhóm hoặc quy trình, tính năng ít dùng, yêu cầu chuyển cấp chưa xử lý và biện pháp hỗ trợ cụ thể kèm người phụ trách.\n\n## Liên kết lộ trình chiến lược\nChỉ gắn ưu tiên sắp tới với năng lực sản phẩm đã xác nhận. Không hứa lịch chưa xác nhận.\n\n## Gia hạn và mở rộng\nNêu ngày gia hạn, sơ đồ bên liên quan, mốc thương mại và mua sắm, giả thuyết mở rộng và hành động chung trong 90 ngày tới."
  },
  "jd-interview-kit": {
    "name": "Mô tả công việc và bộ phỏng vấn",
    "description": "Khi soạn mô tả công việc, phiếu chấm điểm vị trí hoặc hướng dẫn phỏng vấn có cấu trúc từ ghi chú tuyển dụng.",
    "outcomeSummary": "Tóm tắt vị trí, năng lực bắt buộc và ưu tiên, câu hỏi có cấu trúc và tiêu chí khách quan.",
    "examplePrompt": "@Mô tả công việc và bộ phỏng vấn soạn phiếu đánh giá và hướng dẫn phỏng vấn từ ghi chú tuyển dụng này",
    "instructions": "Dùng ghi chú về vị trí để soạn bộ tài liệu tuyển dụng theo các mục sau.\n\n## Vị trí và kết quả sau 90 ngày\nGiải thích dễ hiểu mục tiêu công việc và kết quả cụ thể mong đợi trong 3–6 tháng đầu.\n\n## Điều kiện\nTách năng lực bắt buộc khỏi kinh nghiệm được ưu tiên.\n\n## Câu hỏi phỏng vấn có cấu trúc\nSoạn 4–6 câu về hành vi và tình huống thực tế gắn với năng lực chính.\n\n## Tiêu chí đánh giá\nVới mỗi câu, nêu đặc điểm của bằng chứng thuyết phục và yếu.\n\nLuôn dùng lời lẽ bao hàm, khách quan, liên quan trực tiếp đến công việc."
  },
  "weekly-rollup": {
    "name": "Tổng hợp nhiều nguồn",
    "description": "Khi gộp cập nhật từ nhiều nhóm, chuỗi trò chuyện hoặc tài liệu thành báo cáo tuần cho lãnh đạo.",
    "outcomeSummary": "Gộp điểm nổi bật, tiến độ theo mảng, vướng mắc giữa các nhóm và quyết định cần từ lãnh đạo.",
    "examplePrompt": "@Tổng hợp nhiều nguồn gộp cập nhật của các nhóm thành báo cáo tuần cho lãnh đạo",
    "instructions": "Gộp cập nhật từ nhiều nhóm hoặc dự án vào một báo cáo cho lãnh đạo.\n\n## Điểm nổi bật\nNêu 3–5 kết quả tác động lớn nhất với chỉ số chính xác từ nguồn.\n\n## Tiến độ theo mảng\nNhóm theo đội hoặc mảng việc, nêu người phụ trách và bỏ ý trùng.\n\n## Trở ngại và phụ thuộc liên nhóm\nChỉ rõ điểm nghẽn, thời hạn bị lỡ và số liệu mâu thuẫn giữa các nguồn.\n\n## Quyết định và vấn đề cần chuyển cấp\nLiệt kê quyết định lãnh đạo cần đưa ra tuần này cùng bối cảnh và phương án.\n\nGiữ nguyên con số và đánh dấu mọi chênh lệch giữa các nguồn, không tự dung hòa."
  },
  "onboarding-plan-30-60-90": {
    "name": "Kế hoạch hội nhập 30, 60, 90 ngày",
    "description": "Khi lập kế hoạch hội nhập theo giai đoạn, danh sách cho nhân viên mới hoặc lịch mốc thử việc.",
    "outcomeSummary": "Mốc 30, 60, 90 ngày theo vị trí, sơ đồ liên hệ, tài liệu và chính sách bắt buộc cùng kết quả đo được.",
    "examplePrompt": "@Kế hoạch hội nhập 30, 60, 90 ngày lập kế hoạch hội nhập cho quản lý cấp cao mới phụ trách vận hành sản phẩm",
    "instructions": "Dựa vào chi tiết vị trí, lập kế hoạch hội nhập 30, 60, 90 ngày thực tế và đo được.\n\n## Nhiệm vụ và chuẩn bị\nTóm tắt mục tiêu, quản lý, người đồng hành, công cụ và quyền cần có, chính sách hoặc tài liệu phải đọc tuần đầu.\n\n## Người cần gặp\nLiệt kê đối tác liên phòng ban, tầm quan trọng từng mối quan hệ và chủ đề trao đổi.\n\n## Ngày 1–30 — Học và làm quen\nHệ thống, khách hàng và quy trình cần tìm hiểu, nhiệm vụ đầu ít rủi ro và kết quả rõ ràng cho buổi đánh giá ngày 30.\n\n## Ngày 31–60 — Đóng góp và bàn giao\nPhạm vi phụ trách có hướng dẫn, hoạt động định kỳ cần tham gia hay chủ trì và đầu ra đo được vào ngày 60.\n\n## Ngày 61–90 — Tự chủ và cải tiến\nKỳ vọng phụ trách độc lập, một đề xuất cải tiến quy trình hoặc chỉ số và tiêu chí đánh giá ngày 90."
  },
  "handbook-policy-draft": {
    "name": "Dự thảo sổ tay nhân viên và chính sách",
    "description": "Khi soạn mục sổ tay, chính sách nhân sự, hướng dẫn nghỉ phép, chi phí hoặc quy trình làm việc.",
    "outcomeSummary": "Cấu trúc thống nhất gồm phạm vi, điều kiện, từng bước, ngoại lệ, người duyệt, ngày hiệu lực và câu hỏi thường gặp.",
    "examplePrompt": "@Dự thảo sổ tay nhân viên và chính sách soạn chính sách làm việc kết hợp và thiết bị làm việc từ xa",
    "instructions": "Soạn chính sách nội bộ hoặc mục sổ tay bằng lời dễ hiểu và dùng đúng các tiêu đề sau.\n\n## Mục đích và phạm vi\nLý do ban hành và người hoặc việc thuộc phạm vi áp dụng.\n\n## Điều kiện và định nghĩa\nNêu loại nhân viên, quy định thâm niên hoặc địa điểm và giải thích thuật ngữ dễ hiểu.\n\n## Quy trình chuẩn\nHướng dẫn từng bước đề nghị, thực hiện và ghi nhận hành động, kèm thời gian xử lý (SLA).\n\n## Ngoại lệ, người phê duyệt và quản trị\nNêu người giải thích chính sách, cách xin và duyệt ngoại lệ, hậu quả vi phạm nếu có.\n\n## Ngày hiệu lực và câu hỏi thường gặp\nNêu ngày hoặc “[Chưa xác định]”, chu kỳ rà soát và 3–4 câu hỏi đáp ngắn. Đánh dấu vấn đề lao động hoặc thuế theo địa phương bằng “[XÁC MINH VỚI NHÂN SỰ/PHÁP CHẾ]”."
  },
  "incident-8d-postmortem": {
    "name": "Rút kinh nghiệm sự cố và báo cáo 8D",
    "description": "Khi tổng kết sự cố, rà soát gián đoạn hoặc viết báo cáo hành động khắc phục 8D.",
    "outcomeSummary": "Báo cáo 8D không quy lỗi gồm ảnh hưởng, diễn biến, khoanh vùng, nguyên nhân đã xác minh và biện pháp phòng ngừa có người phụ trách.",
    "examplePrompt": "@Rút kinh nghiệm sự cố và báo cáo 8D chuyển diễn biến gián đoạn này thành báo cáo không quy lỗi",
    "instructions": "Viết báo cáo sự cố khách quan, không quy lỗi theo cấu trúc 8D.\n\n## Tác động và phạm vi\nDịch vụ, khách hàng bị ảnh hưởng, mức nghiêm trọng, thời điểm bắt đầu và xử lý xong kèm múi giờ và tác động đo được.\n\n## Diễn biến\nLiệt kê theo trình tự phát hiện, phân loại, giảm thiểu và khôi phục hoàn toàn.\n\n## Khoanh vùng\nNêu biện pháp tức thời đã ngăn ảnh hưởng tới khách hàng và cách xác minh phục hồi.\n\n## Nguyên nhân gốc và yếu tố góp phần\nTách rõ nguyên nhân đã xác minh khỏi giả thuyết còn bỏ ngỏ.\n\n## Hành động khắc phục và phòng ngừa\nDùng bảng hoặc danh sách nêu hành động, người phụ trách, hạn và tín hiệu xác minh.\n\nTập trung vào hệ thống, quy trình và biện pháp bảo vệ, không đổ lỗi cá nhân."
  },
  "change-announcement": {
    "name": "Thông báo thay đổi và phát hành",
    "description": "Khi viết ghi chú phát hành, thông báo khung giờ bảo trì hoặc thay đổi vận hành.",
    "outcomeSummary": "Nêu thay đổi, đối tượng chịu ảnh hưởng, thời gian, phương án hoàn tác và việc người nhận cần làm.",
    "examplePrompt": "@Thông báo thay đổi và phát hành soạn thông báo bảo trì cho đợt nâng cấp thứ Bảy",
    "instructions": "Soạn thông báo thay đổi hoặc phát hành rõ ràng theo bốn mục.\n\n## Nội dung thay đổi\nTóm tắt thay đổi và lợi ích bằng lời dễ hiểu, tránh biệt ngữ nội bộ ở phần đầu.\n\n## Ai chịu ảnh hưởng và khi nào\nNhóm, công cụ hoặc quy trình liên quan, ngày chính xác, khung giờ và múi giờ.\n\n## Việc cần làm\nNêu từng bước và thời hạn hoặc ghi rõ “Không cần làm gì.”\n\n## Hoàn tác và hỗ trợ\nNêu thời gian ngừng dự kiến hoặc cách dự phòng, kế hoạch hoàn tác nếu cần và nơi báo lỗi."
  },
  "prd-spec-draft": {
    "name": "PRD và đặc tả chức năng",
    "description": "Khi viết tài liệu yêu cầu sản phẩm (PRD), đặc tả tính năng, câu chuyện người dùng hoặc tiêu chí nghiệm thu.",
    "outcomeSummary": "PRD đầy đủ nêu vấn đề, câu chuyện, tiêu chí kiểm thử được, phần loại trừ, trường hợp biên, chỉ số và triển khai.",
    "examplePrompt": "@PRD và đặc tả chức năng soạn PRD ủy quyền phê duyệt theo vai trò từ ghi chú này",
    "instructions": "Viết tài liệu yêu cầu sản phẩm (PRD) ngắn gọn để kỹ sư có thể triển khai.\n\n## Vấn đề và mục tiêu\nAi gặp vấn đề, bằng chứng tác động và kết quả đo được mong muốn cho người dùng hoặc doanh nghiệp.\n\n## Câu chuyện và yêu cầu chức năng\nXếp luồng theo ưu tiên (“Là [vai trò], tôi muốn … để …”), kèm tiêu chí nghiệm thu rõ ràng, kiểm thử được (Given / When / Then hoặc danh sách đánh số).\n\n## Ngoài mục tiêu\nLiệt kê rõ hạng mục bị loại để giới hạn thiết kế và phát triển.\n\n## Trường hợp biên, quyền và lỗi\nBao gồm trạng thái trống, xử lý đồng thời, kiểm tra quyền, xử lý lỗi và tương thích ngược.\n\n## Chỉ số thành công và triển khai\nXác định KPI chính, giới hạn bảo vệ, sự kiện đo từ xa, giai đoạn triển khai và điều kiện hoàn tác. Nêu rõ câu hỏi sản phẩm hay kỹ thuật còn mở."
  },
  "adr-rfc-review": {
    "name": "Quyết định kiến trúc và rà soát RFC",
    "description": "Khi viết hoặc rà soát ADR, RFC kỹ thuật, thiết kế kiến trúc hệ thống hoặc so sánh đánh đổi kỹ thuật.",
    "outcomeSummary": "Phân tích ADR/RFC gồm bối cảnh, bảng phương án, đánh đổi, tác động bảo mật, dữ liệu, di chuyển và tính đảo ngược.",
    "examplePrompt": "@Quyết định kiến trúc và rà soát RFC rà soát rủi ro di chuyển, thiếu sót bảo mật và đánh đổi trong RFC này",
    "instructions": "Soạn hoặc đánh giá phản biện bản ghi quyết định kiến trúc (ADR) hoặc RFC kỹ thuật theo các mục sau.\n\n## Bối cảnh và yếu tố chi phối kiến trúc\nNêu vấn đề kỹ thuật, ràng buộc quy mô, độ trễ, tính nhất quán và yêu cầu phi chức năng.\n\n## Bảng so sánh phương án\nSo sánh ít nhất 2–3 phương án khả thi gồm hiện trạng về độ phức tạp, hiệu năng, gánh nặng vận hành, chi phí và thời gian bàn giao.\n\n## Quyết định và đánh đổi\nNêu phương án chọn hoặc đề xuất, lý do thắng và nhược điểm chủ động chấp nhận.\n\n## Bảo mật, dữ liệu và di chuyển\nĐánh giá ranh giới xác thực và truy cập, chuyển lược đồ hay lưu trữ, triển khai không gián đoạn, tương thích ngược và kiểu lỗi.\n\n## Khả năng đảo ngược và câu hỏi còn mở\nĐánh giá quyết định có thể đảo ngược hay không, cách hoàn tác và câu hỏi cụ thể cản trở phê duyệt."
  },
  "campaign-brief-positioning": {
    "name": "Đề bài chiến dịch và định vị",
    "description": "Khi lập đề bài tiếp thị, định vị ra mắt sản phẩm, kế hoạch thông điệp GTM hoặc đầu ra theo kênh.",
    "outcomeSummary": "Đề bài GTM gồm đối tượng, định vị, trụ cột thông điệp, kênh, KPI, đầu ra và lịch trình.",
    "examplePrompt": "@Đề bài chiến dịch và định vị lập đề bài ra mắt phiên bản bảo mật doanh nghiệp quý 4",
    "instructions": "Lập đề bài chiến dịch đưa sản phẩm ra thị trường (GTM) có thể thực hiện.\n\n## Mục tiêu và đối tượng\nMột mục tiêu kinh doanh chính, chân dung hay nhóm khách hàng lý tưởng (ICP) và động lực mua hoặc khó khăn chính.\n\n## Định vị và thông điệp\nMột câu định vị, tiêu đề thu hút và 3 bằng chứng dựa trên sự thật về sản phẩm.\n\n## Kênh và sản phẩm sáng tạo\nBảng gồm kênh (web, email, mạng xã hội, sự kiện, hỗ trợ bán hàng), tài sản hoặc đầu ra, lời kêu gọi hành động (CTA) và người phụ trách.\n\n## KPI và đo lường\nChỉ số chuyển đổi chính, tín hiệu tương tác sớm, cách quy kết, mức cơ sở và mục tiêu (“Chưa xác định” nếu thiếu).\n\n## Lịch và danh sách ra mắt\nCác mốc từ chốt nội dung tới ra mắt và tổng kết. Không bịa lời khách hàng hoặc so sánh chưa kiểm chứng."
  },
  "competitive-battlecard": {
    "name": "Thẻ so sánh đối thủ",
    "description": "Khi lập thẻ cạnh tranh, so sánh đối thủ, kịch bản thắng thua hoặc xử lý phản đối.",
    "outcomeSummary": "Thẻ bán hàng có điểm mạnh yếu, kịch bản phản hồi, câu hỏi gợi mở và bằng chứng đã xác minh.",
    "examplePrompt": "@Thẻ so sánh đối thủ tạo thẻ bán hàng so sánh nền tảng của ta với đối thủ X",
    "instructions": "Lập thẻ cạnh tranh ngắn gọn, dùng ngay, chỉ dựa trên sự thật đã xác minh.\n\n## Đối thủ và định vị\nNơi họ thắng, phân khúc, mô hình giá nếu có tài liệu và cách họ chào hàng cạnh tranh với ta.\n\n## So sánh trực tiếp\nLập bảng trung thực về **điểm ta thắng**, **điểm mạnh của họ** và **điểm ngang nhau** để người bán không bất ngờ.\n\n## Kịch bản xử lý phản đối\nVới 3–5 tuyên bố hay phản đối chính, viết lời đáp theo **Ghi nhận → Đổi góc nhìn → Chứng minh**.\n\n## Câu hỏi khám phá\nĐề xuất 3–5 câu hỏi mở để người mua tự nhận ra hạn chế về bảo mật, TCO, ràng buộc hay triển khai.\n\n## Bằng chứng và xác minh\nChỉ dùng câu chuyện khách hàng hoặc số liệu đối sánh đã kiểm chứng. Gắn “[CẦN XÁC MINH: …]” cho tuyên bố chưa rõ và tránh tin đồn hạ thấp đối thủ."
  },
  "kpi-anomaly-analysis": {
    "name": "Phân tích bất thường KPI và chỉ số",
    "description": "Khi chẩn đoán KPI giảm, chỉ số tăng vọt, chuyển đổi bất thường, chênh lệch doanh thu hoặc biến động bảng điều khiển.",
    "outcomeSummary": "Kiểm tra chất lượng dữ liệu trước, rồi phân khúc, phễu, yếu tố bên ngoài và mùa vụ, xếp giả thuyết và truy vấn xác minh.",
    "examplePrompt": "@Phân tích bất thường KPI và chỉ số tìm lý do tỷ lệ kích hoạt tuần giảm 18% hôm thứ Ba",
    "instructions": "Điều tra mức tăng hoặc giảm đột biến có hệ thống, không vội kết luận.\n\n## 1. Xác định bất thường và kiểm tra dữ liệu trước\nNêu định nghĩa chính xác, đường cơ sở, thay đổi quan sát được, độ lớn và thời điểm. Trước khi coi là biến động kinh doanh thật, kiểm tra gián đoạn theo dõi, trễ ETL hoặc luồng dữ liệu, đổi lược đồ hay định nghĩa, lưu lượng bot và thay đổi mẫu số.\n\n## 2. Phân khúc và phễu\nPhân rã theo chiều dữ liệu nổi bật nhất (kênh thu hút, địa lý, nền tảng hoặc thiết bị, hạng khách hàng, nhóm cùng kỳ, bước phễu) để phân biệt tác động rộng hay cục bộ.\n\n## 3. Phát hành nội bộ và yếu tố ngoài hoặc mùa vụ\nĐối chiếu triển khai gần đây, thay đổi giá hoặc chiến dịch, kỳ hóa đơn, ngày lễ và chu kỳ theo thứ trong tuần.\n\n## 4. Xếp hạng giả thuyết và xác minh\nXếp 2–4 giả thuyết theo khả năng và tác động. Với từng giả thuyết, nêu truy vấn SQL, kiểm tra bảng điều khiển hoặc truy vấn nhật ký cụ thể để xác nhận hay bác bỏ và người theo dõi ngay. Tách kết quả xác nhận khỏi giả thuyết còn mở."
  }
} satisfies SkillTemplatePack;
