# ReadClue — Vì sao phải dùng app mình?

Khung chiến lược đã chốt cho demo tuần 3. **[V]** là thông tin đọc được từ nguồn, gồm cả mô tả của nhà cung cấp. **[I]** là giả thuyết hoặc kết quả cần chứng minh. Các mục tiêu dưới đây chưa phải số liệu thử nghiệm.

## 1. ReadClue giải quyết vấn đề gì?

Giúp học sinh luyện Đọc hiểu Ngữ văn, biết mình mất điểm ở đâu và tự sửa được, đồng thời giảm công soạn đề và chấm bài cho giáo viên.

## 2. Ai dùng, ai trả tiền?

| Đối tượng | Lý do sử dụng | Ai chi tiền [I] |
|---|---|---|
| Học sinh lớp 9 | Ôn thi vào 10, cải thiện điểm | Phụ huynh trả cho gói ôn thi |
| Học sinh lớp 6–8 | Luyện bài giáo viên giao | Miễn phí |
| Giáo viên | Soạn đề nhanh, chấm cả lớp | Miễn phí cơ bản |
| Phụ huynh | Biết con yếu gì, tiến bộ ra sao | Khách hàng chính dự kiến |
| Trung tâm | Quản lý nhiều lớp, chấm số lượng lớn | Theo số học sinh |

## 3. Vì sao phải dùng ReadClue?

Đối thủ đã làm được từng phần. ChatGPT và Gemini hỗ trợ soạn đề, giải thích, chấm bài. Azota và OLM hỗ trợ giao bài và đã dùng AI chấm tự luận. HocKha có thi thử vào 10 và chấm AI theo barem. Loigiaihay và VietJack có kho đề Đọc hiểu ngoài SGK. Phạm vi đã kiểm của từng sản phẩm nằm ở phụ lục A.

Xem [features.md](features.md) để biết:
- Mỗi tính năng phải bằng hay hơn đối thủ nào.
- Cách so trực tiếp với HocKha, Azota và OLM.
- Ngưỡng thành công của từng tính năng.

**Khác biệt phải chứng minh là cả vòng học [I].**

> Làm bài → Chấm từng ý → Chỉ ý thiếu → Gợi mở → Tô căn cứ → Tự sửa → Luyện lại điểm yếu → Báo cáo tiến bộ.

## 4. Demo nên tập trung vào gì?

| Mức | Phạm vi |
|---|---|
| **P0 · demo tuần 3** | Đề thi thử Đọc hiểu vào 10. AI chấm từng ý, gợi ý và cho sửa. Giáo viên nhập văn bản để AI soạn đề, chấm cả lớp và phát hiện học sinh cần hỗ trợ. Báo cáo phụ huynh tối thiểu. |
| **P1** | Nhập đề bằng ảnh, học khi mất mạng, phân tích mở rộng. |
| **P2** | AI trên máy, chấm phần Viết. |

## 5. Kiếm tiền thế nào?

- **Miễn phí** cho học sinh luyện tập và giáo viên tạo lớp, giao bài.
- **Gói phụ huynh** thử 79.000đ/tháng cho luyện thi chuyên sâu, báo cáo tuần và lộ trình 12 tuần.
- **Gói trung tâm** thu theo số học sinh.

## 6. Điều đáng lo nhất

**Chưa có bằng chứng phụ huynh sẵn sàng trả tiền riêng cho luyện Đọc hiểu Ngữ văn.** Bốn ngưỡng quyết định trong thử nghiệm là giáo viên tiết kiệm ≥ 30% thời gian, AI chấm khớp giáo viên ≥ 85%, học sinh quay lại ngày 7 ≥ 40% và ≥ 30% phụ huynh chấp nhận giá thử.

**Chiến lược** là đi qua giáo viên để tới học sinh, dùng kết quả học tập để thuyết phục phụ huynh trả tiền. Bắt đầu từ lớp 9 ôn thi vào 10.

> **Ghi chú sau kiểm chứng [V], 22/12/2026.** [HocKha][hkfree] công bố cả thi thử và chấm từng ý đều miễn phí. [Azota][azpractice] có gợi ý và làm lại. [OLM][olmph] có báo cáo cho phụ huynh. Chưa xác minh được sản phẩm nào nối đủ tám bước trên cùng bài Đọc hiểu lớp 9. [I] Lý do mua cần kiểm là con tự sửa được lỗi và làm tốt hơn ở bài mới, trong khi giáo viên giảm được công chữa bài.

## Phụ lục A. Đối thủ làm được bước nào?

Mỗi ô dẫn tới nguồn đã xem. **Có** xác nhận thao tác được mô tả, **Một phần** chỉ xác nhận một phần thao tác hoặc một bối cảnh khác. **Chưa rõ [I]** nghĩa là nguồn dẫn kèm chưa đủ để kết luận. Chỉ ghi **Không** khi có bằng chứng loại trừ. Với cột gộp, liên kết cho biết sản phẩm nào có bằng chứng, không suy rộng cho cả nhóm. Cột ReadClue là đích theo [roadmap][road] và [ticket][tickets], chưa phải kết quả kiểm thử.

| Bước | ChatGPT / Gemini | AI Hay / Gauth / QANDA | Azota | OLM | HocKha | Loigiaihay / VietJack | ReadClue đích [I] |
|---|---|---|---|---|---|---|---|
| 1. Làm bài theo đề | [Một phần][study] · [quiz][quiz] | [Chưa rõ][hay] [I] | [Có][azpractice] | [Có][olmtap] | [Có][hockha] | [Một phần][lgh] · [đề][vj] | [Có · B4][road] |
| 2. Chấm từng ý theo barem | [Một phần][rubric] | [Một phần][qanda] | [Một phần][azota] | [Một phần][olmsrc] | [Có][hkfree] | [Chưa rõ][vj] [I] | [Có · A2][road] |
| 3. Chỉ ý cụ thể còn thiếu | [Một phần][study] | [Một phần][qanda] | [Một phần][azota] | [Chưa rõ][olmsrc] [I] | [Một phần][hkfree] | [Chưa rõ][lgh] [I] | [Có · C3][road] |
| 4. Gợi mở trước khi lộ đáp án | [Một phần][study] · [gợi ý][gemlearn] | [Chưa rõ][gauthweb] [I] | [Một phần][azpractice] | [Chưa rõ][olmtap] [I] | [Chưa rõ][hkchat] [I] | [Chưa rõ][lgh] [I] | [Có · A3][road] |
| 5. HS tô căn cứ và đối chiếu đoạn đúng | [Chưa rõ][gemlearn] [I] | [Chưa rõ][qanda] [I] | [Chưa rõ][azpractice] [I] | [Chưa rõ][olmtap] [I] | [Chưa rõ][hockha] [I] | [Chưa rõ][vj] [I] | [Có · T08/C2][road] |
| 6. Tự sửa và so điểm hai lần | [Một phần][study] | [Chưa rõ][qanda] [I] | [Một phần][azpractice] | [Một phần][olmretry] | [Chưa rõ][hockha] [I] | [Chưa rõ][lgh] [I] | [Có · C3][road] |
| 7. Luyện lại đúng kỹ năng × thể loại yếu | [Một phần][quiz] | [Chưa rõ][gauthweb] [I] | [Một phần][azskills] | [Một phần][olmweak] | [Chưa rõ][hkreview] [I] | [Chưa rõ][vj] [I] | [Có · C4/T13][road] |
| 8. Báo PH điểm đề, lỗi và việc tiếp theo | [Chưa rõ][quiz] [I] | [Chưa rõ][hay] [I] | [Một phần][azskills] | [Một phần][olmph] | [Chưa rõ][hkfree] [I] | [Chưa rõ][lgh] [I] | [Có · D5/T30][tickets] |

### Bằng chứng và giới hạn

- **ChatGPT và Gemini [V].** [Study mode][study] có câu hỏi, phản hồi và gợi ý, đôi khi vẫn đưa đáp án trực tiếp. [OpenAI Academy][rubric] mô tả phản hồi theo rubric tải lên. [Gemini][gemlearn] hỗ trợ câu hỏi mở và [quiz có gợi ý, tổng kết điểm cần tập trung][quiz]. Chưa xác nhận thang chấm Văn 9 tự động và lịch ôn theo thể loại.
- **AI Hay, Gauth và QANDA [V].** [AI Hay][hay] và [Gauth][gauthweb] cho chụp bài để hỏi. [QANDA][qanda] nhận cả quá trình giải để kiểm và góp ý. Chưa xác minh việc tách điểm theo từng ý Văn hay chặn lời giải trước lần sửa.
- **Azota [V].** GV có thể [đặt tiêu chí, nhận điểm và nhận xét, áp dụng cho các bài sau][azota]. [Chế độ luyện][azpractice] cho gợi ý và làm lại. [Thống kê năng lực][azskills] theo dõi nhiều lần theo yêu cầu cần đạt cho GV. Chưa xác nhận ba chức năng nối liền trên câu Văn tự luận, tự giao lại bài hay gửi PH báo cáo theo thang thi.
- **OLM [V].** Có [đề Văn vào 10][olmtap]. [Bài công bố chấm AI][olmsrc] nói về kỳ thi thử tốt nghiệp THPT. [Làm lại ở điểm dừng video][olmretry], [cá nhân hoá][olmweak] và [báo cáo cho PH][olmph] là các mô tả riêng. Chưa xác minh chấm AI trên đề riêng của mọi GV THCS.
- **HocKha [V].** [Đề Hà Nội 2026][hockha] có đồng hồ và nút chấm từng câu. [Hướng dẫn luyện thi][hkfree] nêu nhận xét từng ý. Chưa xác nhận trích chính xác lời HS để chứng minh điểm, lưu lần sửa và chuyển lỗi sang bài tiếp theo.
- **Loigiaihay và VietJack [V].** [Kho lớp 6–12][lgh] và [ngữ liệu nghị luận lớp 9][vj] có bài ngoài SGK. Xem đáp án giúp tự đối chiếu, chưa chứng minh hệ thống đọc bản nháp và chỉ ra ý còn thiếu của từng em.

**Kết luận [I].** Kho đề, bấm giờ, chấm tự luận, gợi ý và báo cáo riêng lẻ đều đã có đối chứng. Chỗ cần thử là nối **trích lời HS khi chấm** với **căn cứ HS tô trong văn bản**, cho sửa trước khi lộ đáp án, chọn bài mới đúng lỗi và giải thích tiến bộ cho PH bằng điểm thi. Ô chưa rõ không phải bằng chứng độc quyền. Trước khi tuyên bố lợi thế, cho cùng một bài thiếu ý chạy qua HocKha, Azota và OLM, ghi lại kết quả từng bước và số thao tác GV phải làm thêm.

## Phụ lục B. App Store Việt Nam ngày 16/12/2026

[V] Tệp cục bộ `description/Phan_mem_giao_duc_Viet_AppStore_2026-12-16(Toàn bộ danh mục).csv` ghi nguồn RSS Apple, danh mục Giáo dục. Đọc bằng CP1258, bỏ 4 dòng đầu, đếm thứ tự từ 1 trong mỗi bảng. Một số chữ đã thành dấu `?` trong tệp nên đối chiếu tên với đường dẫn và ID Apple. Có **99 dòng Miễn phí (M), 99 Doanh thu (D), 98 Trả phí (T)**, tổng cộng 296 lượt, 262 ID khác nhau. Tệp nằm ngoài Git nên các vị trí đối chiếu được ghi ngay dưới đây.

| Quan sát [V] | Cách dùng tín hiệu [I] |
|---|---|
| Không nhận ra tên nào chuyên luyện Đọc hiểu Ngữ văn tiếng Việt THCS trong cả ba bảng. | App đa môn có thể đã phục vụ nhu cầu này. Bảng xếp hạng không bao quát web, Android và sản phẩm ngoài top. |
| Ngoại ngữ đứng cao ở D, gồm Duolingo D1, ELSA Speak D5, Hala D6, Speak D10 và Praktika D23. Nhóm trợ lý học tập có Astra AI D13, Gauth M6/D37, AI Hay M16/D67, QANDA D77 và Solvely D78. | Đối thủ khi học sinh bí bài là thao tác [chụp đề để hỏi Gauth][gauth]. Đo xem các em có chịu đọc lại và sửa trước khi tìm lời giải. |
| LingQ D32, Reading Eggs D46, Du Chinese D64 và Epic D90 liên quan đến đọc hoặc học ngôn ngữ. [LeapAhead][leap] D14 và [BookCast][book] D35 thiên về tóm tắt sách. | Không gộp tất cả thành doanh thu luyện đọc hiểu. Chưa suy ra được mức chi cho Văn lớp 9. |
| Lingokids D8 và Monkey Junior D12 phục vụ trẻ nhỏ. Babilala ở M79, không thấy tại D. | Có tín hiệu về sản phẩm cho trẻ. CSV không cho biết người mua là phụ huynh nào. |
| TNMaker D34 và TNMaker Pro D97 đều ghi chấm trắc nghiệm. Bản Pro đứng đầu bảng Trả phí. [QuestionBank - Ôn thi vào 10][qb] của MN VIETNAM CO., LTD ở vị trí 33 bảng Trả phí, mô tả ôn **Lịch sử**. | Có sản phẩm thu tiền cho việc chấm và ôn thi. Chưa đủ để kết luận giáo viên Văn trả tiền chấm tự luận. |
| vnEdu Connect M9, eNetViet M20, OLM M22, LotusLMS M26, SISAP Phụ huynh M33, Onluyen M36, K12Online M38, vnEdu LMS M41, Edu.One M42, Google Classroom M45, VioEdu - Học Sinh M65, Azota Teacher M78. Kahoot! M90, Khan Academy M95, Wayground M99 cũng xuất hiện. | Thử gửi liên kết bài qua kênh lớp đang dùng. Chỉ đầu tư tích hợp khi giáo viên thực sự phải nhập lại danh sách hoặc điểm. |

[V] Không tìm thấy HocKha trong tên hoặc URL của CSV. [Đề thi thử trực tuyến][hockha] cho thấy đối thủ web có thể nằm ngoài cả ba bảng.

**Hai cách đọc trái chiều [I]** — Nhu cầu có thể chưa được phục vụ tốt, hoặc gia đình thấy đề miễn phí và lớp học hiện tại đã đủ. Thứ hạng một ngày không cho biết doanh số, tỉ trọng thị trường, nhu cầu chưa được đáp ứng hay mức sẵn lòng trả. Kiểm bằng hành vi ở phụ lục E.

## Phụ lục C. 12 use case gắn với kế hoạch

HS là học sinh, GV là giáo viên, PH là phụ huynh, TT là trung tâm. Số bước theo phụ lục A. Hai cột cuối là giả thuyết [I] và phép đo, chưa có kết quả. Xem [bảng ticket][tickets] và [đợt A–F][road].

| Mã · vai · mức | Khi nào, làm gì và bước liên quan | Ticket / đợt | Miễn phí hoặc đã có | Trả phí | Lý do đổi cần kiểm và số đo |
|---|---|---|---|---|---|
| UC-01 · HS9 · P0 | Trước kỳ thi, làm đề có giờ, nộp và nhận điểm cùng nhận xét từng câu (1–3). Khoá điểm trước khi chữa. | T07, T25/B4 | HocKha, đề PDF | HOCMAI, gia sư | Biết mất điểm ở đâu và chuyển thẳng sang sửa. Đo chênh điểm lần đầu trên hai đề tương đương ngày 1 và 14. |
| UC-02 · HS · P0 | Thiếu ý, xem danh sách đạt/thiếu, lần lượt xem đoạn cần đọc, câu hỏi gợi mở, câu căn cứ. Tô dẫn chứng, sửa một lần rồi so hai điểm (2–6). | T08, T09, T23/A2, A3, T26/C2, C3 | ChatGPT, Gemini | Gia sư chữa bài | Tự bổ sung ý trước khi lộ đáp án. Đo số câu sửa đúng / số câu thiếu ý lần đầu, kèm độ khớp A5. |
| UC-03 · HS · P0 | Đến ngày ôn, mở “Nhiệm vụ hôm nay”, làm bài mới đúng kỹ năng × thể loại yếu và câu sai đến hạn 1, 3, 7 ngày (7). | T13, T26/C4 | Sổ lỗi, đặt lịch | OLM VIP | Kiểm khả năng làm câu mới cùng dạng. Đo tỉ lệ đúng lần đầu ở câu mới và quay lại ngày 7. |
| UC-04 · HS6–8 · P0 | Khi GV giao bài, mở lớp đã được đồng ý, làm, nộp và sửa câu sai (1–6). | T10, T26/C3 | Phiếu giấy, Google Classroom | Lớp học thêm | Không phải chép câu trả lời giữa hai công cụ. Đo số em nộp / số em được giao. Đo riêng khối 6–8 khi mở rộng. |
| UC-05 · GV · P0 | Trước buổi dạy, dán văn bản hoặc PDF có lớp chữ, duyệt 5 câu ở 3 mức và tiêu chí từng ý, sửa rồi giao (chuẩn bị 1–2). | T05, T06, T27/D2 | ChatGPT và công cụ giao bài sẵn có | ChatGPT Plus, Azota Point | Giảm nhập lại. Đo phút soạn đến giao, tỉ lệ câu duyệt nguyên, sửa hoặc loại. |
| UC-06 · GV · P0 | Khi cả lớp nộp, đối chiếu ý với lời HS, sửa điểm, lọc nhóm cần chú ý và chọn bài bù (2–3, 7). | T11, T23/A2, T24/A5, T27/D3 | Chấm tay, bảng tính | Azota AI, trợ giảng | Tìm nhóm sai chung mà ít phải chấm lại. Đo phút duyệt, tỉ lệ ý sửa và tổng thời gian UC-05 + 06. |
| UC-07 · PH · P0 | Trước khi con vào lớp thật, đọc phạm vi dữ liệu, đồng ý hoặc từ chối, có đường rút lại và xoá (điều kiện trước 1 và 8). | T14, T29/F | Phiếu giấy | Hệ thống quản lý trường trả phí | Kiểm được quyền tham gia. Đo số hồ sơ có xác nhận hợp lệ / số HS vào lớp thật, yêu cầu 100%. Không bán quyền rút lại. |
| UC-08 · PH · P0 | Cuối tuần, GV kiểm báo cáo riêng gồm điểm Đọc hiểu ước tính /4, kỹ năng yếu nhất và việc tuần tới (8 → 7). | [T30](../tickets/T30-bao-cao-phu-huynh-toi-thieu.md), D5, tách từ T17 | Hỏi GV, sổ liên lạc | Gia sư báo riêng | PH biết con nên làm bài nào. Đo tỉ lệ chọn đúng bài gợi ý và chấp nhận 79.000đ/tháng. |
| UC-09 · TT · P1 | Khi nhiều lớp cùng nộp, dùng chung rubric, duyệt theo lớp và tổng hợp kết quả (2–3, 8). | Sau thử nghiệm, chưa có ticket riêng | Bảng tính, chia lớp thủ công | Trợ giảng, gói tổ chức | Giảm công tổng hợp. Đo phút xử lý 100 bài và chi phí/HS hoạt động. |
| UC-10 · GV · P1 | Chỉ có đề giấy, chụp ảnh rõ, soát lỗi nhận dạng, duyệt trước khi giao (chuẩn bị 1). | T16, ảnh khó T21/P2 | Gõ lại | Azota OCR | Đo phút/đề kể cả sửa lỗi và số câu nhận dạng sai. |
| UC-11 · HS · P1 | Mất mạng giữa bài, tiếp tục trên bản đã lưu, gửi khi có mạng (1 → 2). | T26/C5, hoãn sang P1 | Làm giấy, PDF | Mua dữ liệu di động | Đo số bài đồng bộ đúng một lần / số bài làm dở khi mất mạng. |
| UC-12 · HS9 · P2 | Khi luyện phần Viết, nộp đoạn văn, xem nhận xét và sửa (2–6). | T21 | Xin GV góp ý | Khoá chữa bài | Đo sai số so với hai GV chấm độc lập trên bộ đo riêng trước khi bật. |

**Không làm** — Giải bài hộ, văn mẫu để chép, bảng xếp hạng công khai và môn ngoài Ngữ văn.

### Giới hạn của đề thi thử [V]

[V] Sau [Nghị quyết 202/2025/QH15][tinh] có 34 đơn vị hành chính cấp tỉnh. Ba đề tuyển sinh năm học 2026–2027 cho thấy vì sao phải ghi rõ địa phương và năm.

| Đề đã đối chiếu [V] | Cách dùng trong ReadClue [I] |
|---|---|
| [Hà Nội][hn] có một bài thơ, 5 câu tự luận Đọc hiểu, lần lượt 0,5 + 0,5 + 1 + 1 + 1 = 4 điểm. | Dùng cho B4. Bài luyện của B2 cũng toàn tự luận nhưng không theo thang 4. Không áp đồng loạt bước điểm 0,25 khi chưa có hướng dẫn chấm từng ý. |
| [TP.HCM][hcm] chia hai phần đọc gắn với viết. Đọc văn bản văn học được 3 điểm, đọc văn bản nghị luận được 1 điểm. | Cùng tổng 4 điểm nhưng cần hai văn bản. Không đổi tên mẫu Hà Nội thành đề TP.HCM. |
| [Thanh Hoá][th] có 5 câu Đọc hiểu, tổng 3 điểm. | Báo cáo theo thang của đề. Không mặc định mọi địa phương đều chấm trên 4. |

**Mẫu báo cáo tuần tối thiểu cho PH, dữ liệu minh hoạ**

> Tuần này con đạt 2,5/4 ở lần làm đầu đề thử Hà Nội. Ở các bài luyện trong tuần, kỹ năng yếu nhất của con là suy luận trong văn nghị luận. Trong 3 câu thuộc nhóm này, con nêu được ý kiến tác giả nhưng thiếu dẫn chứng ở 2 câu. Sau gợi ý, con tự bổ sung đúng 1 câu. Tuần tới, con làm bài nghị luận được giao và gạch chân câu làm bằng chứng trước khi trả lời.

Đây là điểm ước tính **trên bài đã làm**, không dự báo điểm thi thật. Ghi rõ số câu quan sát trong tuần. Nếu thiếu dữ liệu, ghi “chưa đủ bài để nhận xét”. GV kiểm và gửi riêng cho đúng PH qua kênh đã đồng ý (Zalo hoặc email). Tuần 3 chỉ dùng dữ liệu lớp mẫu. Đợt F có thể gửi thủ công. Không gửi bài làm cả lớp hay yêu cầu mua gói để rút đồng ý.

## Phụ lục D. Phương án thay thế và mốc giá

[I] Đây là các lựa chọn cần hỏi lại trong phỏng vấn. Cột miễn phí gồm cả phần công khai hoặc công cụ trường đã cấp. Nguồn cho từng app nằm ở A, B hoặc liên kết tại đây.

| Nhu cầu | Không chi thêm | Khi trả phí |
|---|---|---|
| HS9 ôn Đọc hiểu | ChatGPT, Gemini, AI Hay, Loigiaihay, VietJack, [đề công khai của OLM][olmtap], [HocKha][hkfree], đề chia sẻ trong nhóm Facebook [I] | Học thêm, gia sư, OLM VIP, HOCMAI, Tuyensinh247. QuestionBank chỉ để so giá app ôn thi môn khác. |
| GV soạn và chấm | Azota chấm tay, OLM, Google Classroom, K12Online, vnEdu LMS, Wayground, ChatGPT | Azota VIP hoặc Point tuỳ tác vụ, OLM VIP, TNMaker Pro cho trắc nghiệm, ChatGPT Plus |
| PH theo dõi | Trao đổi với GV, eNetViet, vnEdu Connect, SISAP Phụ huynh khi trường đã cấp | Gia sư báo miệng, trung tâm gửi nhận xét |

[V] [SISAP][sisap] có cả nhận xét của GV và kênh trao đổi. [Quy định dạy thêm][tt29] cho phép học sinh cuối cấp tự nguyện đăng ký ôn thi trong trường theo kế hoạch, không thu tiền. [I] Hỏi PH thông tin gì họ vẫn thiếu sau khi nhận nhận xét hoặc tham gia lớp ôn miễn phí.

### Giá đối chiếu ngày 22/12/2026

Giá theo từng nguồn [V], có cả khoá cũ và khuyến mại đã qua. Không dùng giá lớp học hay gói nhiều môn làm bằng chứng PH sẽ mua riêng phần Đọc hiểu.

| Sản phẩm | Mốc giá và phạm vi |
|---|---|
| [HocKha][hkfree] | 0đ cho đề và chấm điểm, không cần tài khoản. Đây là phương án miễn phí gần nhất với UC-01. |
| [OLM VIP][vip] | 1.400.000đ/năm, tặng thêm 6 tháng theo thông báo 08/09/2026. Chưa xác nhận giá gia hạn hiện tại. |
| [HOCMAI HM10 Tổng ôn Ngữ văn][hm] | 1.500.000đ/khoá, bế giảng 30/06/2026. |
| [Tuyensinh247 S3 Văn vào 10][tsgia] | 899.000đ/khoá luyện đề có video chữa, hạn 31/07/2027. |
| [QuestionBank][qb] | 199.000đ mua app trắc nghiệm Lịch sử. |
| [Lớp Văn 9 cô Diệu Thu][thu], [PICEN][picen], [gia sư Văn 9][gs] | Hai lớp niêm yết 120.000đ/buổi và 900.000đ/5 buổi. Một hồ sơ gia sư tại Hà Nội ghi 230.000đ/buổi. Đây là ví dụ, không phải giá bình quân. |
| [Azota VIP giáo viên][azvip] và [AI chấm bài][azota] | Có kỳ hạn 1 và 12 tháng. Chưa xác minh số tiền VIP GV [I]. AI cần nạp riêng, [số Point phụ thuộc khối lượng xử lý][point], chưa đủ dữ liệu quy ra đồng/bài. |
| [TNMaker Pro][tn] | 249.000đ mua ứng dụng chấm trắc nghiệm. |
| [ChatGPT Plus][gptgia] | Giá web công bố 20 USD/tháng, không quy đổi sang giá thanh toán tại Việt Nam. |

[I] Mức thử 79.000đ/tháng thấp hơn một buổi ở hai lớp trên. Nếu dùng ba tháng, tổng là 237.000đ. Đặt cạnh lựa chọn 0đ của HocKha để hỏi PH đã chi cho việc chữa bài và theo dõi tiến bộ ra sao.

## Phụ lục E. Đo bốn con số trong thử nghiệm

[T15 và T29/F][tickets] dự kiến 20 HS lớp 9 trong 14 ngày, sau khi hoàn tất UC-07. Ngưỡng là tiêu chí quyết định [I]. Mỗi phép đo ghi số quan sát, mẫu số và trường hợp thiếu dữ liệu. Mẫu nhỏ dùng để chọn hướng thử tiếp.

### E1. Giáo viên tiết kiệm ≥ 30% thời gian

- Tuần 0, mỗi GV bấm giờ theo cách cũ cho một đề và một lớp. Ghi riêng phút tìm và soạn, giao, chấm và trả bài, số câu tự luận và số bài nộp. Trong thử nghiệm dùng cùng GV, quy mô lớp, số câu và độ khó tương đương.
- Ghi trên app từ lúc dán hoặc tải văn bản đến giao bài và từ bài nộp đầu tiên đến duyệt xong điểm. GV đối chiếu nhật ký, cộng công chuẩn bị ngoài app và trừ thời gian chờ HS, nghỉ hoặc làm việc khác ở cả hai lần. Chỉ đếm một lần nếu hai khoảng trùng nhau.
- Mức tiết kiệm của từng GV là **100 × (phút cũ − phút ReadClue) / phút cũ**. So trung vị với 30%, báo riêng phút soạn và phút chấm. Thiếu mốc cũ, mốc cũ bằng 0 hoặc lớp không tương đương thì đo lại. Nếu hụt, tìm bước còn tốn công trước khi mở rộng D2.

### E2. AI chấm khớp giáo viên ≥ 85%

- [A5/T24][road] dùng ít nhất 80 bài có nhãn GV, chốt cùng rubric trước khi chạy. **Độ khớp = số bài trùng kết luận đạt/không đạt / số bài có nhãn hợp lệ**. Ghi riêng lỗi mô hình, không lấy kết quả dự phòng thay cho AI. Chỉ bật cho HS khi độ khớp ≥ 85% và sai số tuyệt đối trung bình ≤ 0,2 trên thang A5.
- Trong D3 lưu phán định từng ý trước và sau khi GV duyệt. **Tỉ lệ ý sửa = số ý GV đổi đạt/không đạt / số ý AI chấm đã được GV kiểm**. Báo cả độ phủ duyệt và tách chấm từ khoá. Tỉ lệ sửa dùng để tìm lỗi rubric, không thay độ khớp A5. Nếu trượt A5, giữ chấm dự phòng và GV duyệt.

### E3. Học sinh quay lại ngày 7 ≥ 40%

- Ngày 1 làm đề đầu. Chia ngẫu nhiên theo mức ban đầu thành nhóm GV giao và nhóm tự chọn, dự kiến 10 em mỗi nhóm, cùng kho. Ngày 7 tính theo ngày lịch Việt Nam, sáu ngày sau ngày 1. Không xếp bài kiểm tra bắt buộc hôm đó.
- Dùng `events` đếm số HS riêng biệt nộp ít nhất một bài luyện ngày 7 / số HS bắt đầu ngày 1. Không tính mở app hay nộp lặp. Mốc chung là 8/20, báo thêm từng nhóm (4/10 tương ứng 40%). Nếu chỉ nhóm được giao đạt, ưu tiên kênh GV.
- Ngày 14 dùng đề tương đương, đảo thứ tự hai đề giữa các em, so điểm lần đầu trước gợi ý của người làm đủ cả hai. Ghi riêng số bỏ dở và câu sửa đúng. Đây là kiểm tra tiến bộ bổ sung.

### E4. ≥ 30% phụ huynh chấp nhận 79.000đ/tháng

- Cuối thử nghiệm gửi riêng báo cáo T30 cho PH đã đồng ý, kèm trang “Đặt trước gói 79.000đ/tháng”, nêu quyền lợi và **chưa thu tiền**. Cho chọn chấp nhận hoặc từ chối giá, sau đó mới mời đặt trước.
- Chốt sau 72 giờ. **Tỉ lệ chấp nhận = số hộ xác nhận chấp nhận giá / số hộ nhận thành công báo cáo kèm giá**. Mỗi hộ tính một lần, không phản hồi vẫn nằm ở mẫu số. Nếu đủ 20 hộ cần ít nhất 6. Báo riêng lượt xem, số hộ hoàn thành đặt trước và gửi lỗi.
- Phỏng vấn 5–8 PH gồm cả người từ chối. Không thay mẫu số bằng số người nhận phỏng vấn. Nếu đạt, thử giao dịch thực ở vòng sau. Nếu hụt, so với cách gia đình đang được GV chữa bài miễn phí và kiểm nhu cầu mua của trung tâm.

### Câu hỏi phỏng vấn

Hỏi trước khi giới thiệu ReadClue. Xin xem ví dụ đã che thông tin cá nhân nếu người tham gia đồng ý. Ghi lại cả lần họ bỏ qua, không tốn tiền hoặc không gặp khó khăn.

**Giáo viên Ngữ văn**

1. Lần gần nhất thầy cô giao Đọc hiểu cho lớp nào, bao nhiêu em đã nộp?
2. Thầy cô tìm văn bản ở đâu, kiểm nguồn và soạn hướng dẫn chấm mất bao lâu?
3. Với bài vừa rồi, từ lúc nhận bài tới khi trả bài, từng bước mất mấy phút?
4. Có câu nào hai em diễn đạt khác nhau khiến thầy cô phải cân nhắc điểm? Thầy cô xử lý ra sao?
5. Lần gần nhất dùng công cụ soạn hoặc chấm, thầy cô phải sửa những gì?
6. Sau khi xem điểm, thầy cô đã đổi bài giao tuần kế tiếp cho nhóm nào?
7. Lần gần nhất mua công cụ hoặc bộ đề, ai duyệt chi, hết bao nhiêu và còn dùng không?

**Học sinh**

1. Lần gần nhất em làm Đọc hiểu là khi nào, ai chọn bài?
2. Khi gặp câu khó đầu tiên, em đã làm gì tiếp theo?
3. Em đã dùng nguồn nào để kiểm tra câu trả lời, mất khoảng bao lâu?
4. Ở câu vừa mất điểm, em đã dựa vào câu nào trong văn bản?
5. Sau khi nhận nhận xét, em đã sửa chỗ nào? Nếu bỏ qua, lúc đó em chuyển sang làm gì?
6. Trong bảy ngày qua, hôm nào em tự mở bài luyện mà không ai nhắc?
7. Lần gần nhất em dừng giữa bài là lúc nào, vì sao và sau đó em có làm tiếp không?

**Phụ huynh**

1. Lần gần nhất anh chị xem điểm Văn của con là khi nào và xem ở đâu?
2. Từ bài đó, anh chị biết con mất điểm ở đâu? Ai đã giải thích?
3. Tuần sau khi có điểm, gia đình đã làm gì và con thực hiện được việc nào?
4. Lần gần nhất tìm lớp hoặc tài liệu ôn vào 10, anh chị đã so những lựa chọn nào, kể cả miễn phí?
5. Tháng vừa rồi gia đình chi bao nhiêu cho Văn, bao nhiêu buổi và phần nào được chữa riêng?
6. Lần gần nhất nhận nhận xét từ GV hoặc gia sư, anh chị nhận qua đâu và làm gì sau đó?
7. Với khoản học gần nhất đã mua, gia hạn hoặc dừng, ai quyết định và dựa trên dấu hiệu gì?

[hkfree]: https://hockha.com/luyen-thi
[azpractice]: https://docs.azota.vn/docs/huong-dan-su-dung/thi-online/cai-dat-che-do-luyen-tap/
[olmph]: https://olm.vn/index.php/gioi-thieu/phu-huynh-va-hoc-sinh
[road]: roadmap.md
[tickets]: ../tickets/README.md
[study]: https://help.openai.com/en/articles/11780217-using-study-mode-in-chatgpt
[quiz]: https://support.google.com/gemini/answer/16275879?hl=en-12
[hay]: https://play.google.com/store/apps/details?hl=vi&id=com.hay1.tintuc
[olmtap]: https://olm.vn/chu-de/de-thi-thu-ki-tuyen-sinh-vao-10-4714892649
[hockha]: https://hockha.com/de-thi/tuyen-sinh-10/ha-noi-so-gddt-ngu-van-2026-ma-000
[lgh]: https://loigiaihay.com/luyen-dang-doc-hieu-c122.html
[vj]: https://www.vietjack.com/tai-lieu-mon-ngu-van/ngu-lieu-ngoai-sgk-lop-9-phan-van-ban-nghi-luan.jsp
[rubric]: https://academy.openai.com/en/public/clubs/higher-education-05x4z/blogs/built-for-better-teaching-5-gpts-every-faculty-member-should-use-2025-08-13
[qanda]: https://qandahelp.qanda.ai/hc/en-us/articles/32992015661337-How-can-I-solve-my-problems
[azota]: https://docs.azota.vn/docs/huong-dan-su-dung/thi-online/cham-bai-thi-tu-luan/
[olmsrc]: https://olm.vn/bai-viet/23000-hoc-sinh-ca-nuoc-tham-gia-thi-thu-tot-nghiep-thpt-tren-may-tinh-cua-olm-675624313
[gemlearn]: https://support.google.com/gemini/answer/16448384?hl=en-ec
[gauthweb]: https://www.gauthmath.com/
[hkchat]: https://hockha.com/chat
[olmretry]: https://olm.vn/chu-de/video-huong-dan-523271/
[azskills]: https://docs.azota.vn/docs/huong-dan-su-dung/thi-online/thong-ke-theo-nang-luc/
[olmweak]: https://olm.vn/?l=bookstore
[hkreview]: https://hockha.com/review
[gauth]: https://apps.apple.com/vn/app/gauth-ai-study-companion/id1542571008
[leap]: https://apps.apple.com/vn/app/leapahead-daily-book-cast/id6472417561?platform=watch
[book]: https://apps.apple.com/vn/app/bookcast-15-minute-insights/id6751876573
[qb]: https://apps.apple.com/vn/app/questionbank-%C3%B4n-thi-v%C3%A0o-10/id1458889669
[tinh]: https://xaydungchinhsach.chinhphu.vn/toan-van-nghi-quyet-so-202-2025-qh15-ve-sap-xep-don-vi-hanh-chinh-cap-tinh-119250612174148722.htm
[hn]: https://img.loigiaihay.com/picture/share_img/2026/0601/de-thi-vao-10-mon-van-ha-noi-nam-2026-1780300633.pdf#page=1
[hcm]: https://loigiaihay.com/de-thi-vao-10-mon-van-tp-ho-chi-minh-nam-2026-a194299.html
[th]: https://loigiaihay.com/de-thi-vao-10-mon-van-thanh-hoa-nam-2026-a194494.html
[sisap]: https://apps.apple.com/vn/app/sisap-ph%E1%BB%A5-huynh/id1445546699
[tt29]: https://xaydungchinhsach.chinhphu.vn/toan-van-thong-tu-quy-dinh-ve-day-them-hoc-them-119260428091222776.htm
[vip]: https://olm.vn/bai-viet/-685680102
[hm]: https://hocmai.vn/khoa-hoc-truc-tuyen/3170/hm10-tong-on-ngu-van.html
[tsgia]: https://tuyensinh247.com/s3-co-lan-luyen-de-thi-thu-vao-10-mon-ngu-van-nam-2027-co-video-chua-k3992.html
[thu]: https://letrandieuthu.com/ngu-van-9-khoa-hoc-luyen-de-online-qua-zoom-tai-hoc-van-co-dieu-thu/
[picen]: https://picen.edu.vn/but-pha-diem-ngu-van-9-san-sang-chinh-phuc-ky-thi-vao-lop-10.html
[gs]: https://giasumienphi.com/gia-su/ngu-van/lop-9
[azvip]: https://docs.azota.vn/docs/huong-dan-su-dung/goi-vip-point/huong-dan-nang-vip/
[point]: https://docs.azota.vn/docs/huong-dan-su-dung/goi-vip-point/xem-lich-su-tru-point/
[tn]: https://apps.apple.com/vn/app/tnmaker-pro-multiple-choice/id1400337727
[gptgia]: https://help.openai.com/en/articles/6950777-what-is-chatgpt-plus
