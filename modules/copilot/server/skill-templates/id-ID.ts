import type { SkillTemplatePack } from "../skill-templates.ts";

export default {
  "project-summary": {
    "name": "Ringkasan proyek",
    "description": "Saat diminta merangkum status, kemajuan, risiko, atau langkah berikutnya dalam proyek.",
    "outcomeSummary": "Ringkasan empat bagian tetap berisi status, pekerjaan selesai, langkah berikutnya beserta penanggung jawab dan tanggal, serta risiko dan keputusan.",
    "examplePrompt": "@Ringkasan proyek rangkum kemajuan minggu ini",
    "instructions": "Rangkum proyek dengan empat judul persis seperti berikut.\n\n## Status\nTulis satu baris tentang apakah proyek sesuai rencana, berisiko, atau menyimpang dari rencana beserta alasannya.\n\n## Selesai\nBuat daftar singkat pekerjaan yang selesai sejak pembaruan terakhir.\n\n## Langkah berikutnya\nDaftarkan pencapaian yang ditargetkan berikutnya beserta penanggung jawab dan tanggal untuk masing-masing jika ada di sumber. Jika tidak tersedia, tulis “Belum ditentukan” tanpa menebak.\n\n## Risiko dan keputusan yang diperlukan\nDaftarkan risiko atau keputusan dan siapa yang perlu memberi masukan. Jika tidak ada, tulis “Tidak ada”.\n\nPertahankan semua nama, angka, dan tanggal persis seperti aslinya. Abaikan hal yang tidak didukung sumber."
  },
  "meeting-actions": {
    "name": "Notulen rapat dan tindakan",
    "description": "Saat diminta membuat notulen, gambaran singkat, atau daftar tindakan dari panggilan, catatan, atau utas.",
    "outcomeSummary": "Keputusan utama, tindakan beserta penanggung jawab dan tenggat, serta pertanyaan terbuka tanpa mengarang fakta.",
    "examplePrompt": "@Notulen rapat dan tindakan ambil keputusan dan tindakan dari catatan ini",
    "instructions": "Ubah catatan, transkrip, atau utas diskusi menjadi notulen yang jelas dengan urutan ini.\n\n## Ringkasan\nJelaskan topik dan hasil utama diskusi dalam satu atau dua kalimat.\n\n## Keputusan utama\nBuat daftar bernomor untuk keputusan yang telah dikonfirmasi. Jika belum ada keputusan akhir, tulis “Tidak ada keputusan tercatat”.\n\n## Tindakan\nGunakan butir dengan format “[Penanggung jawab] — [Tindakan] (Tenggat: [tanggal atau belum ditentukan])”. Cantumkan hanya penanggung jawab dan tanggal yang dinyatakan secara eksplisit dalam sumber.\n\n## Pertanyaan terbuka\nDaftarkan pertanyaan yang belum terjawab atau tindak lanjut yang masih memerlukan masukan.\n\nPertahankan semua nama, angka, dan tanggal secara tepat. Jangan mengarang komitmen atau fakta yang tidak ada di sumber."
  },
  "external-reply": {
    "name": "Draf balasan eksternal",
    "description": "Saat diminta membuat draf balasan email atau pesan untuk pelanggan, mitra, atau penerima eksternal lainnya.",
    "outcomeSummary": "Pokok jawaban, hal yang perlu diverifikasi secara internal, dan draf balasan profesional yang siap ditinjau.",
    "examplePrompt": "@Draf balasan eksternal jawab pertanyaan pelanggan ini tentang tanggal pengiriman",
    "instructions": "Siapkan balasan eksternal untuk ditinjau dalam tiga bagian.\n\n## Pokok jawaban\nJawab pertanyaan penerima dalam dua hingga empat butir singkat.\n\n## Verifikasi internal terlebih dahulu\nDaftarkan harga, jadwal, SLA, kebijakan, atau detail teknis yang harus dikonfirmasi secara internal sebelum dikirim. Jika semuanya sudah diverifikasi, tulis “Tidak ada”.\n\n## Draf balasan untuk ditinjau\nTulis balasan yang sopan, jelas, dan profesional dalam bahasa penerima. Tandai detail yang belum pasti dengan “[VERIFIKASI: …]” tanpa menebak. Jangan menjanjikan diskon, ketentuan hukum, atau tanggal pasti tanpa persetujuan."
  },
  "shorten-polish": {
    "name": "Ringkas dan perhalus",
    "description": "Saat diminta mempersingkat, memadatkan, atau memperhalus teks tanpa kehilangan fakta.",
    "outcomeSummary": "Memangkas panjang teks hingga sekitar setengahnya sambil mempertahankan fakta, angka, tanggal, dan nada asli. Langsung menampilkan hasil akhir.",
    "examplePrompt": "@Ringkas dan perhalus padatkan pembaruan ini menjadi catatan singkat",
    "instructions": "Persingkat dan perhalus teks yang diberikan hingga kira-kira setengah panjang aslinya.\n\n- Pertahankan semua fakta, nama, angka, tanggal, dan komitmen.\n- Jaga nada dan maksud asli penulis.\n- Hapus pengulangan, ungkapan mengambang, kalimat pengisi, dan pembukaan panjang.\n- Utamakan kalimat singkat dan kata yang lugas dan sederhana.\n\nLangsung tampilkan teks akhir tanpa pengantar, label, atau komentar."
  },
  "executive-pyramid-memo": {
    "name": "Memo eksekutif piramida (SCQA)",
    "description": "Untuk menulis memo eksekutif, ringkasan keputusan SCQA, usulan bagi pimpinan, atau rekomendasi satu halaman.",
    "outcomeSummary": "Memo SCQA satu halaman yang diawali permintaan keputusan, lalu bukti, risiko, dan pertimbangan untung rugi.",
    "examplePrompt": "@Memo eksekutif piramida (SCQA) ubah catatan ini menjadi ringkasan keputusan satu halaman bagi pimpinan",
    "instructions": "Tulis memo eksekutif sesuai prinsip piramida dan kerangka SCQA. Dahulukan jawaban dan batasi hingga satu halaman (kurang dari 400 kata).\n\n## Keputusan yang diminta\nDalam paling banyak dua kalimat, jelaskan rekomendasi atau keputusan yang diminta, siapa yang harus menyetujui, dan tenggatnya.\n\n## Konteks (SCQA)\n- **Situasi** — Fakta awal yang disepakati semua pihak.\n- **Komplikasi** — Apa yang berubah, gagal, atau memicu urgensi.\n- **Pertanyaan** — Satu pertanyaan inti yang harus diputuskan pimpinan.\n- **Jawaban** — Arah yang disarankan dalam satu kalimat tegas.\n\n## Argumen utama\nKelompokkan semua bukti ke dalam tiga butir yang tidak tumpang tindih (MECE). Awali setiap butir dengan simpulan, lalu angka tepat atau fakta dari sumber.\n\n## Risiko, konsekuensi, dan alternatif\nSebutkan konsekuensi utama, alternatif terbaik yang ditolak beserta alasannya, dan langkah mitigasi konkret. Tandai metrik yang belum ada dengan “[VERIFIKASI: …]” tanpa menaksirnya."
  },
  "internal-comms-update": {
    "name": "Pengumuman internal dan kabar untuk seluruh karyawan",
    "description": "Untuk menulis pengumuman perusahaan, kabar rapat umum, berita organisasi, atau edaran internal dengan tanya jawab.",
    "outcomeSummary": "Judul jelas, perubahan, pihak terdampak, tanggal berlaku, tindakan, dan pertanyaan umum karyawan.",
    "examplePrompt": "@Pengumuman internal dan kabar untuk seluruh karyawan buat pengumuman rapat umum tentang sasaran baru triwulan ketiga",
    "instructions": "Tulis pengumuman internal yang mudah dipahami karyawan dengan susunan berikut.\n\n## Judul dan ringkasan\nJudul singkat dan dua kalimat agar berita dipahami dalam sepuluh detik.\n\n## Perubahan dan alasannya\nJelaskan dengan bahasa sederhana tanpa jargon dan kaitkan dengan prioritas perusahaan atau tim.\n\n## Pihak terdampak dan tanggal berlaku\nSebutkan tim, lokasi, atau peran yang terdampak, tanggal berlaku yang tepat, dan tonggak peralihan.\n\n## Yang perlu Anda lakukan\nNomori langkah beserta tenggat dan tautan atau penanggung jawab. Jika tidak ada, tulis “Anda tidak perlu melakukan apa pun.”\n\n## Pertanyaan umum (FAQ)\nJawab 3–5 pertanyaan praktis karyawan secara jujur dan berikan saluran untuk pertanyaan lanjutan. Jangan mengarang tanggal atau komitmen kebijakan."
  },
  "expense-quote-check": {
    "name": "Pemeriksaan biaya dan penawaran",
    "description": "Untuk mencari salah hitung dan kekurangan pada klaim biaya, faktur, penawaran pemasok, atau tabel anggaran.",
    "outcomeSummary": "Memeriksa hitungan per butir, konsistensi pajak dan mata uang, bukti atau syarat yang hilang, lalu menandai kejanggalan.",
    "examplePrompt": "@Pemeriksaan biaya dan penawaran periksa hitungan dan syarat yang kurang pada penawaran pemasok ini",
    "instructions": "Periksa klaim biaya, faktur, atau penawaran pemasok dan laporkan temuan sesuai bagian berikut.\n\n## Total dan perhitungan\nCek jumlah, harga satuan, subtotal, diskon, tarif pajak, mata uang, dan total akhir. Kutip angka persis dan tandai selisih.\n\n## Butir yang kurang atau tidak jelas\nTandai tanggal, data pemasok, nomor pajak, masa berlaku, syarat pembayaran, batas lingkup, atau bukti wajib yang belum ada.\n\n## Kebijakan dan anggaran\nSorot biaya tidak wajar, butir ganda, atau yang memerlukan persetujuan.\n\n## Pertanyaan sebelum persetujuan\nBuat daftar singkat pertanyaan untuk pemohon atau pemasok. Jangan mengubah angka sumber tanpa memberi tahu."
  },
  "contract-risk-brief": {
    "name": "Ringkasan risiko kontrak",
    "description": "Untuk meninjau kontrak, MSA, SLA, atau NDA guna menemukan ketentuan komersial dan klausul risiko utama.",
    "outcomeSummary": "Merangkum ketentuan, menyoroti risiko tanggung jawab, kekayaan intelektual, perpanjangan, dan pengakhiran, serta mencatat pertanyaan bagi tim hukum.",
    "examplePrompt": "@Ringkasan risiko kontrak soroti ketentuan komersial dan risiko utama dalam perjanjian ini",
    "instructions": "Siapkan ringkasan terstruktur untuk tim bisnis dan hukum.\n\n## Ketentuan komersial\nPara pihak, lingkup, biaya, jadwal pembayaran, jangka waktu, dan mekanisme perpanjangan.\n\n## Klausul risiko yang perlu ditinjau\nTandai klausul penting dengan nomor pasal yang tepat jika tersedia. Bahas batas tanggung jawab, ganti rugi, kepemilikan hak kekayaan intelektual, kerahasiaan dan pengelolaan data, perubahan sepihak, eksklusivitas, dan hak pengakhiran.\n\n## Pertanyaan untuk tim hukum dan pihak lain\nUrutkan usulan revisi atau pertanyaan klarifikasi yang spesifik berdasarkan dampak.\n\nAkhiri dengan satu baris bahwa ini ringkasan tinjauan operasional dan bukan nasihat hukum resmi."
  },
  "monthly-close-reconciliation": {
    "name": "Tutup buku bulanan dan rekonsiliasi",
    "description": "Untuk menyiapkan daftar tutup buku, rekonsiliasi buku besar, telaah akrual, atau audit antarperusahaan.",
    "outcomeSummary": "Daftar periksa akrual, eliminasi antarperusahaan, selisih bank dan buku besar, serta kesiapan persetujuan.",
    "examplePrompt": "@Tutup buku bulanan dan rekonsiliasi tinjau selisih akhir bulan ini dan catatan kesiapan tutup buku",
    "instructions": "Audit dokumen penutupan, catatan neraca saldo, atau lembar rekonsiliasi dengan susunan berikut.\n\n## Kesiapan tutup buku\nNyatakan “Siap disetujui”, “Menunggu penyesuaian”, atau “Terhambat”, jumlah hal yang belum beres, dan ringkasan materialitas.\n\n## Daftar periksa rekonsiliasi inti\nPeriksa status dan bukti untuk 1) akrual dan pisah batas pendapatan serta beban, 2) rekonsiliasi bank dengan buku besar dan kliring kas, 3) kecocokan buku pembantu piutang, utang, dan aset tetap, 4) saldo dan eliminasi antarperusahaan, 5) gaji, pajak, dan pengukuran kembali valuta asing.\n\n## Selisih dan jurnal penyesuaian\nDalam tabel atau butir, cantumkan akun, selisih buku dengan rekening koran, penyebab (waktu atau kesalahan), penanggung jawab jurnal usulan, dan penanda materialitas.\n\n## Hambatan persetujuan dan langkah lanjut\nUrutkan tugas sebelum persetujuan pengendali keuangan berdasarkan prioritas, lengkap dengan penanggung jawab dan tenggat. Kutip angka persis tanpa mengubahnya diam-diam."
  },
  "vendor-rfp-comparison": {
    "name": "Perbandingan RFP dan penawaran pemasok",
    "description": "Untuk membandingkan jawaban RFP, penawaran pemasok, biaya TCO, komitmen SLA, atau opsi pengadaan.",
    "outcomeSummary": "Matriks TCO setara, kesenjangan komersial dan SLA, temuan keamanan, dan bahan negosiasi.",
    "examplePrompt": "@Perbandingan RFP dan penawaran pemasok bandingkan TCO tiga tahun dan celah SLA ketiga penawaran ini",
    "instructions": "Nilai dan bandingkan jawaban RFP atau penawaran pemasok sesuai bagian berikut.\n\n## Matriks TCO yang disetarakan\nSandingkan dalam tabel dengan dasar sama biaya tahun pertama, total tiga tahun, biaya penerapan dan pengenalan, kelebihan pemakaian, mata uang, dan batas kenaikan saat perpanjangan tahunan. Tandai biaya yang hilang dengan “Tidak diungkapkan”.\n\n## Ketentuan komersial dan SLA\nBandingkan siklus tagihan, syarat pembayaran, SLA ketersediaan dan kredit layanan, tingkat respons dukungan, masa ikatan, serta ketentuan keluar dan portabilitas data.\n\n## Celah keamanan, privasi, dan kepatuhan\nSorot sertifikasi yang belum ada (SOC 2, ISO 27001), jawaban lokasi penyimpanan data, pengungkapan DPA dan subprosesor, atau hak audit yang kurang.\n\n## Rekomendasi dan negosiasi\nUrutkan finalis dengan pertimbangan untung rugi dan cantumkan 3–5 permintaan konkret terkait ketentuan atau lingkup untuk putaran penawaran terbaik terakhir (BAFO)."
  },
  "board-financial-brief": {
    "name": "Narasi laporan keuangan untuk dewan",
    "description": "Untuk menulis ringkasan keuangan dewan, analisis perubahan pendapatan dan margin, daya tahan kas, atau selisih anggaran.",
    "outcomeSummary": "Narasi eksekutif perubahan pendapatan, margin, dan daya tahan kas, penyebab selisih, serta prakiraan.",
    "examplePrompt": "@Narasi laporan keuangan untuk dewan susun ulasan keuangan triwulan kedua dari tabel laba rugi dan kas ini",
    "instructions": "Tulis ulasan untuk investor dan dewan berdasarkan angka yang diberikan saja.\n\n## Ikhtisar keuangan\nDalam tabel ringkas atau daftar, bandingkan realisasi dengan rencana dan periode lalu untuk pendapatan, margin kotor, beban operasi, EBITDA/laba bersih, kas akhir, pemakaian kas bulanan, dan waktu hingga kas habis.\n\n## Perubahan pendapatan, margin, dan kas\nJelaskan faktor positif dan negatif tiap selisih material (volume, harga dan bauran, retensi dan kehilangan pelanggan, jumlah staf, perbedaan waktu satu kali).\n\n## Prakiraan dan sensitivitas terkini\nRangkum perubahan prospek tahunan, asumsi kenaikan dan penurunan, serta indikator pendahulu untuk triwulan berikutnya.\n\n## Ulasan manajemen dan permintaan kepada dewan\nJelaskan singkat prioritas alokasi modal, mitigasi risiko, dan persetujuan resmi dewan yang diperlukan. Jangan menyamarkan selisih material lewat pembulatan atau mengarang metrik."
  },
  "policy-compliance-check": {
    "name": "Pemeriksaan kebijakan dan celah kepatuhan",
    "description": "Untuk mengaudit draf, alur kerja, atau praktik bisnis sesuai kebijakan internal atau aturan regulator.",
    "outcomeSummary": "Mencocokkan dokumen atau praktik dengan persyaratan, mengurutkan celah menurut keparahan, dan mencatat perbaikan.",
    "examplePrompt": "@Pemeriksaan kebijakan dan celah kepatuhan periksa draf retensi data ini berdasarkan kebijakan privasi internal kami",
    "instructions": "Bandingkan draf, alur kerja, atau praktik dengan kebijakan internal atau acuan regulasi yang disebutkan.\n\n## Lingkup dan acuan\nSebutkan objek tinjauan, kebijakan atau aturan rujukan, dan bahan acuan yang masih dibutuhkan agar verifikasi lengkap.\n\n## Daftar celah menurut keparahan\nKelompokkan temuan ke tingkat **tinggi**, **sedang**, dan **rendah**. Untuk tiap celah, kutip pasal yang tepat, kutip atau rujuk praktik yang bertentangan, dan jelaskan risiko operasional atau regulasi.\n\n## Kesesuaian terkonfirmasi\nSebutkan secara singkat persyaratan yang jelas terpenuhi beserta buktinya.\n\n## Rencana perbaikan\nUsulkan perubahan redaksi, kontrol tambahan, atau langkah persetujuan yang konkret beserta penanggung jawab. Akhiri dengan satu baris bahwa pemeriksaan kepatuhan operasional ini bukan nasihat hukum resmi."
  },
  "deal-review": {
    "name": "Tinjauan transaksi dan peluang",
    "description": "Untuk meninjau catatan kebutuhan pelanggan, peluang penjualan, atau perkembangan penjualan suatu akun.",
    "outcomeSummary": "Memetakan sasaran, pemangku kepentingan, bukti anggaran dan jadwal, hambatan, serta langkah konkret agar transaksi maju.",
    "examplePrompt": "@Tinjauan transaksi dan peluang rangkum catatan penjajakan dan informasi yang kurang untuk akun ini",
    "instructions": "Susun tinjauan kebutuhan pelanggan atau peluang menurut bagian berikut.\n\n## Sasaran dan kendala pelanggan\nHasil bisnis yang diinginkan dan alasannya sekarang.\n\n## Pemangku kepentingan dan keputusan\nPendukung internal yang diketahui, pemegang anggaran, penilai teknis, dan langkah persetujuan. Tandai yang belum diketahui.\n\n## Lingkup, anggaran, dan jadwal\nPersyaratan terkonfirmasi, indikasi anggaran, target mulai operasi, dan alternatif pesaing.\n\n## Kesenjangan dan risiko\nPisahkan fakta yang dikonfirmasi pelanggan dari asumsi yang belum terbukti.\n\n## Langkah berikutnya\nTindak lanjut konkret dengan penanggung jawab dan tanggal sasaran."
  },
  "support-triage": {
    "name": "Triase dan balasan dukungan",
    "description": "Untuk memilah tiket pelanggan, keluhan, atau laporan masalah dan menulis tanggapan awal yang jelas.",
    "outcomeSummary": "Mengelompokkan keparahan dan gejala, mencatat kekurangan data diagnostik dan jalur eskalasi, lalu menyusun balasan empatik.",
    "examplePrompt": "@Triase dan balasan dukungan pilah tiket pelanggan ini dan buat draf balasan awal",
    "instructions": "Bahas tiket atau keluhan pelanggan dalam empat bagian.\n\n## Ringkasan triase\nUsulan tingkat keparahan (P1/P2/P3), area produk terdampak, dampak bagi pengguna, dan gejala utama.\n\n## Data diagnostik yang kurang\nRincian untuk mengulang atau mengisolasi masalah (langkah, waktu kejadian, akun atau lingkungan, pesan galat).\n\n## Penerusan internal\nBila perlu, sarankan tim atau jalur eskalasi dan jelaskan alasannya.\n\n## Draf balasan pelanggan\nTanggapi dengan tenang, empati, dan jelas. Akui dampaknya, sampaikan langkah segera, dan tanyakan hanya rincian penting yang belum ada. Jangan menjanjikan waktu perbaikan yang belum dipastikan."
  },
  "b2b-proposal-draft": {
    "name": "Proposal B2B dan presentasi eksekutif",
    "description": "Untuk membuat proposal penjualan B2B, presentasi solusi, ringkasan lingkup kerja, atau justifikasi ROI bagi calon pelanggan.",
    "outcomeSummary": "Proposal berpusat pada pelanggan berisi kendala, lingkup solusi, jadwal bertahap, ROI, dan ringkasan komersial.",
    "examplePrompt": "@Proposal B2B dan presentasi eksekutif buat proposal eksekutif dari catatan penjajakan ini",
    "instructions": "Tulis proposal B2B meyakinkan dan berbukti sesuai prioritas pelanggan yang terdokumentasi.\n\n## Ringkasan eksekutif dan tantangan pelanggan\nUraikan sasaran bisnis, masalah saat ini, dan biaya tidak bertindak dengan istilah calon pelanggan.\n\n## Solusi dan batas lingkup\nHubungkan kemampuan ke tiap kebutuhan prioritas. Pisahkan **Dalam lingkup** dan **Di luar lingkup / tahap mendatang** agar hasil serah terima jelas.\n\n## Jadwal penerapan bertahap\nBagi penerapan dalam tahap jelas (penjajakan dan penyiapan, uji coba, peluncuran) dengan tanggung jawab pelanggan dan pemasok.\n\n## ROI yang diharapkan dan ringkasan komersial\nUraikan sumber nilai terukur berdasarkan asumsi terverifikasi saja, lalu tingkat penawaran atau struktur harga. Tandai harga, diskon, atau tanggal yang belum disetujui dengan “[VERIFIKASI: …]”.\n\n## Usulan langkah berikutnya\nAjukan dua atau tiga tindakan bersama yang konkret dengan tanggal sasaran menuju penandatanganan."
  },
  "deal-review-meddpicc": {
    "name": "Tinjauan transaksi dan diagnosis risiko (MEDDPICC)",
    "description": "Untuk memeriksa transaksi perusahaan yang kompleks dengan MEDDPICC, mendiagnosis risiko prakiraan, atau menyiapkan tinjauan penjualan.",
    "outcomeSummary": "Kartu skor MEDDPICC menilai bukti dan celah di delapan dimensi, risiko utama, dan rencana tujuh hari.",
    "examplePrompt": "@Tinjauan transaksi dan diagnosis risiko (MEDDPICC) audit peluang perusahaan ini dan tandai risiko prakiraan",
    "instructions": "Tinjau catatan peluang secara ketat dengan MEDDPICC. Pisahkan bukti dari pelanggan dan asumsi penjual.\n\n## Transaksi dan prakiraan\nAkun, tahap, nilai kontrak tahunan (ACV) atau nilai transaksi, target penutupan, dan prakiraan berbukti (komitmen, skenario terbaik, atau berisiko).\n\n## Kartu skor MEDDPICC\nNilai tiap dimensi “Terverifikasi”, “Sebagian”, atau “Belum ada” dengan bukti nyata atau celah yang jelas.\n- **Metrik (M)** Dampak terukur yang dikonfirmasi pembeli.\n- **Pengambil keputusan anggaran (E)** Nama, akses langsung, dan prioritas pribadi.\n- **Kriteria (D)** Syarat teknis, komersial, dan keamanan.\n- **Keputusan (D)** Validasi, urutan persetujuan, dan tanggal.\n- **Dokumen (P)** Jadwal tinjauan hukum, keamanan, dan pengadaan.\n- **Masalah (I)** Pemicu dan urgensi bagi pimpinan.\n- **Pendukung (C)** Wewenang, pengaruh, dan bukti dukungan.\n- **Persaingan (C)** Pemasok saat ini, pesaing, dan risiko tidak bertindak.\n\n## Risiko utama dan rencana tujuh hari\nSebutkan tiga hambatan penutupan terbesar dan tindakan konkret dengan penanggung jawab dan tanggal untuk memeriksa atau menutup tiap celah minggu ini."
  },
  "qbr-renewal-deck": {
    "name": "Kerangka QBR dan perpanjangan",
    "description": "Untuk menyiapkan tinjauan bisnis triwulanan (QBR), presentasi keberhasilan pelanggan, ulasan adopsi, atau rencana perpanjangan dan perluasan.",
    "outcomeSummary": "Kerangka QBR dan perpanjangan berisi ROI aktual, celah adopsi, keselarasan peta jalan, dan perluasan.",
    "examplePrompt": "@Kerangka QBR dan perpanjangan buat agenda QBR triwulan ketiga dan perpanjangan dari ringkasan kondisi pelanggan ini",
    "instructions": "Buat kerangka tinjauan bisnis triwulanan (QBR) dan perpanjangan dari data penggunaan dan hasil pelanggan.\n\n## Ringkasan nilai bagi pimpinan\nSorot 3–4 hasil yang sesuai tujuan awal pelanggan dan kutip angka penggunaan atau ROI persis dari sumber.\n\n## Kondisi adopsi dan kendala\nRangkum penggunaan aktif tiap tim atau alur, fitur yang jarang dipakai, eskalasi dukungan terbuka, dan langkah pelatihan konkret beserta penanggung jawab.\n\n## Keselarasan peta jalan strategis\nKaitkan prioritas mendatang hanya dengan kemampuan produk yang sudah pasti. Jangan menjanjikan tanggal yang belum dikonfirmasi.\n\n## Perpanjangan dan perluasan\nSebutkan tanggal perpanjangan, peta pemangku kepentingan, tonggak komersial dan pengadaan, hipotesis perluasan, serta tindakan bersama 90 hari ke depan."
  },
  "jd-interview-kit": {
    "name": "Deskripsi pekerjaan dan paket wawancara",
    "description": "Untuk membuat deskripsi kerja, kartu penilaian peran, atau panduan wawancara terstruktur dari catatan rekrutmen.",
    "outcomeSummary": "Ringkasan peran, syarat wajib dan nilai tambah, pertanyaan terstruktur, dan indikator penilaian objektif.",
    "examplePrompt": "@Deskripsi pekerjaan dan paket wawancara buat kartu penilaian peran dan panduan wawancara dari catatan rekrutmen ini",
    "instructions": "Susun paket rekrutmen berdasarkan catatan peran dengan bagian berikut.\n\n## Peran dan hasil 90 hari\nJelaskan misi peran dan hasil konkret dalam 3–6 bulan pertama dengan bahasa sederhana.\n\n## Kualifikasi\nPisahkan kemampuan wajib dari pengalaman yang menjadi nilai tambah.\n\n## Pertanyaan wawancara terstruktur\nBuat 4–6 pertanyaan perilaku dan skenario praktis sesuai kompetensi inti.\n\n## Rubrik penilaian\nUntuk tiap pertanyaan, jelaskan ciri bukti kuat dan lemah.\n\nGunakan bahasa inklusif, objektif, dan relevan dengan pekerjaan di seluruh materi."
  },
  "weekly-rollup": {
    "name": "Rangkuman berbagai sumber",
    "description": "Untuk menyatukan kabar tim, utas obrolan, atau dokumen menjadi laporan mingguan bagi pimpinan.",
    "outcomeSummary": "Menggabungkan sorotan, progres per bidang, hambatan lintas tim, dan keputusan pimpinan yang diperlukan.",
    "examplePrompt": "@Rangkuman berbagai sumber gabungkan kabar tim ini menjadi laporan mingguan bagi pimpinan",
    "instructions": "Satukan perkembangan beberapa tim atau proyek dalam satu laporan bagi pimpinan.\n\n## Sorotan eksekutif\nTiga hingga lima hasil paling berdampak dengan metrik persis dari sumber.\n\n## Kemajuan per bidang\nKelompokkan menurut tim atau bidang, cantumkan penanggung jawab, dan hapus duplikasi.\n\n## Hambatan dan ketergantungan lintas tim\nNyatakan dengan jelas hambatan, jadwal yang mundur, dan angka yang bertentangan.\n\n## Keputusan dan eskalasi\nCantumkan keputusan pimpinan minggu ini beserta konteks dan pilihan.\n\nPertahankan angka persis dan tandai selisih antarsumber tanpa menutupinya."
  },
  "onboarding-plan-30-60-90": {
    "name": "Rencana orientasi 30, 60, dan 90 hari",
    "description": "Untuk membuat rencana orientasi bertahap, daftar periksa karyawan baru, atau jadwal masa percobaan.",
    "outcomeSummary": "Tonggak peran pada hari ke-30, 60, dan 90, peta perkenalan, bacaan serta kebijakan wajib, dan hasil terukur.",
    "examplePrompt": "@Rencana orientasi 30, 60, dan 90 hari buat rencana orientasi untuk manajer senior operasi produk yang baru",
    "instructions": "Dari rincian peran, susun rencana orientasi 30, 60, dan 90 hari yang praktis dan terukur.\n\n## Misi peran dan persiapan\nRangkum misi, atasan, pendamping, alat dan akses, serta kebijakan atau dokumen wajib baca pada minggu pertama.\n\n## Pihak utama yang perlu ditemui\nSebutkan mitra lintas fungsi, arti tiap hubungan, dan usulan topik diskusi.\n\n## Hari 1–30 — Belajar dan beradaptasi\nSistem, pelanggan, dan proses untuk dipelajari, tugas awal berisiko rendah, serta hasil jelas untuk tinjauan hari ke-30.\n\n## Hari 31–60 — Berkontribusi dan menghasilkan\nTanggung jawab terbimbing, kegiatan rutin yang diikuti atau dipimpin, dan hasil terukur hari ke-60.\n\n## Hari 61–90 — Mandiri dan memperbaiki\nHarapan tanggung jawab mandiri, satu usulan perbaikan proses atau metrik, dan kriteria evaluasi hari ke-90."
  },
  "handbook-policy-draft": {
    "name": "Draf buku pedoman dan kebijakan karyawan",
    "description": "Untuk menulis bagian buku pedoman, kebijakan SDM, panduan cuti atau biaya, atau prosedur kerja.",
    "outcomeSummary": "Struktur seragam berisi lingkup, kelayakan, langkah, pengecualian, pemberi persetujuan, tanggal berlaku, dan tanya jawab.",
    "examplePrompt": "@Draf buku pedoman dan kebijakan karyawan susun kebijakan kerja hibrida dan perlengkapan kerja jarak jauh",
    "instructions": "Tulis kebijakan internal atau bagian pedoman dengan bahasa sederhana dan judul persis berikut.\n\n## Tujuan dan lingkup\nAlasan kebijakan dan siapa atau apa yang dicakup.\n\n## Kelayakan dan definisi\nTentukan kategori karyawan, aturan masa kerja atau lokasi, dan jelaskan istilah secara sederhana.\n\n## Prosedur standar\nJelaskan langkah pengajuan, pelaksanaan, dan pencatatan oleh karyawan beserta waktu penanganan (SLA).\n\n## Pengecualian, pemberi persetujuan, dan tata kelola\nSebutkan penafsir kebijakan, cara mengajukan dan menyetujui pengecualian, serta konsekuensi pelanggaran bila relevan.\n\n## Tanggal berlaku dan pertanyaan umum\nBerikan tanggal atau “[Belum ditentukan]”, siklus peninjauan, dan 3–4 tanya jawab singkat. Tandai hal ketenagakerjaan atau pajak setempat dengan “[PERIKSA DENGAN SDM/TIM HUKUM]”."
  },
  "incident-8d-postmortem": {
    "name": "Tinjauan insiden dan laporan 8D",
    "description": "Untuk menyusun tinjauan insiden, ulasan gangguan, atau laporan tindakan korektif 8D.",
    "outcomeSummary": "Tinjauan 8D tanpa menyalahkan dengan dampak, kronologi, pembatasan, akar sebab terverifikasi, dan pencegahan beserta penanggung jawab.",
    "examplePrompt": "@Tinjauan insiden dan laporan 8D ubah kronologi gangguan ini menjadi tinjauan tanpa menyalahkan",
    "instructions": "Tulis tinjauan insiden faktual tanpa menyalahkan siapa pun menurut struktur 8D.\n\n## Dampak dan lingkup\nLayanan dan pelanggan terdampak, keparahan, waktu mulai dan selesai beserta zona waktu, serta dampak terukur.\n\n## Kronologi\nUrutkan deteksi, triase, mitigasi, dan pemulihan penuh dalam butir waktu.\n\n## Pembatasan dampak\nTindakan segera yang menghentikan dampak pada pelanggan dan cara memastikan pemulihan.\n\n## Akar penyebab dan faktor pendukung\nPisahkan akar penyebab yang terverifikasi dari hipotesis terbuka.\n\n## Tindakan korektif dan pencegahan\nDalam tabel atau daftar, cantumkan tindakan, penanggung jawab, tenggat, dan indikator verifikasi.\n\nFokus pada sistem, proses, dan pengamanan tanpa menyalahkan individu."
  },
  "change-announcement": {
    "name": "Pemberitahuan perubahan dan rilis",
    "description": "Untuk menulis catatan rilis, pemberitahuan jadwal pemeliharaan, atau pengumuman perubahan operasi.",
    "outcomeSummary": "Menjelaskan perubahan, pihak terdampak, waktu, rencana pengembalian, dan tindakan tepat bagi penerima.",
    "examplePrompt": "@Pemberitahuan perubahan dan rilis tulis pemberitahuan pemeliharaan untuk peningkatan hari Sabtu",
    "instructions": "Tulis pengumuman perubahan atau rilis yang jelas dalam empat bagian.\n\n## Yang berubah\nJelaskan perubahan dan manfaat dengan bahasa sederhana tanpa jargon internal di awal.\n\n## Siapa yang terdampak dan kapan\nTim, alat, atau alur terdampak, tanggal tepat, rentang waktu, dan zona waktu.\n\n## Tindakan yang diperlukan\nBeri langkah dan tenggat atau tulis “Tidak diperlukan tindakan apa pun.”\n\n## Pengembalian dan dukungan\nJelaskan perkiraan waktu henti atau perilaku cadangan, rencana pengembalian bila perlu, dan tempat melaporkan masalah."
  },
  "prd-spec-draft": {
    "name": "PRD dan spesifikasi fungsional",
    "description": "Untuk menyusun dokumen kebutuhan produk (PRD), spesifikasi fitur, cerita pengguna, atau kriteria penerimaan.",
    "outcomeSummary": "PRD lengkap dengan masalah, cerita pengguna, kriteria teruji, pengecualian, kasus batas, metrik, dan peluncuran.",
    "examplePrompt": "@PRD dan spesifikasi fungsional buat PRD pendelegasian persetujuan berdasarkan peran dari catatan ini",
    "instructions": "Tulis dokumen kebutuhan produk (PRD) ringkas dan siap untuk tim teknis.\n\n## Masalah dan tujuan\nSiapa yang menghadapi masalah, bukti dampak, dan hasil terukur yang dituju bagi pengguna atau bisnis.\n\n## Cerita pengguna dan kebutuhan fungsional\nPrioritaskan alur (“Sebagai [peran], saya ingin … agar …”) dengan kriteria penerimaan jelas dan bisa diuji (Given / When / Then atau pemeriksaan bernomor).\n\n## Di luar tujuan\nRinci hal di luar lingkup agar batas desain dan pengembangan jelas.\n\n## Kasus batas, izin, dan kegagalan\nBahas keadaan kosong, konkurensi, pemeriksaan izin, penanganan kesalahan, dan kompatibilitas mundur.\n\n## Metrik keberhasilan dan peluncuran\nTentukan KPI utama, batas pengaman, peristiwa telemetri, tahapan peluncuran, dan pemicu pengembalian. Tandai pertanyaan produk atau teknis yang masih terbuka."
  },
  "adr-rfc-review": {
    "name": "Keputusan arsitektur dan tinjauan RFC",
    "description": "Untuk menulis atau meninjau ADR, RFC teknis, desain arsitektur sistem, atau perbandingan kompromi teknis.",
    "outcomeSummary": "Analisis ADR/RFC mencakup konteks, matriks opsi, kompromi, dampak keamanan, data, migrasi, dan kemungkinan pemulihan.",
    "examplePrompt": "@Keputusan arsitektur dan tinjauan RFC tinjau risiko migrasi, celah keamanan, dan kompromi dalam RFC ini",
    "instructions": "Susun atau tinjau secara kritis catatan keputusan arsitektur (ADR) atau RFC teknis dengan bagian berikut.\n\n## Konteks dan pendorong arsitektur\nJelaskan masalah teknis, batas skala, latensi, konsistensi, dan kebutuhan nonfungsional.\n\n## Tabel perbandingan opsi\nBandingkan setidaknya 2–3 opsi layak termasuk kondisi sekarang dari sisi kompleksitas, kinerja, beban operasi, biaya, dan waktu penyerahan.\n\n## Keputusan dan kompromi\nSebutkan pilihan atau rekomendasi, alasan keunggulan, dan kekurangan yang sengaja diterima.\n\n## Dampak keamanan, data, dan migrasi\nNilai batas autentikasi dan akses, migrasi skema atau penyimpanan, peluncuran tanpa henti layanan, kompatibilitas mundur, dan mode kegagalan.\n\n## Kemungkinan pembalikan dan pertanyaan terbuka\nNilai apakah keputusan permanen atau dapat dibalik, jalur pengembalian, dan pertanyaan yang menghambat persetujuan."
  },
  "campaign-brief-positioning": {
    "name": "Arahan kampanye dan pemosisian",
    "description": "Untuk membuat arahan kampanye, pemosisian peluncuran produk, pesan GTM, atau hasil per kanal.",
    "outcomeSummary": "Arahan GTM mencakup audiens, posisi, pilar pesan, bauran kanal, KPI, hasil, dan jadwal.",
    "examplePrompt": "@Arahan kampanye dan pemosisian buat arahan peluncuran versi keamanan perusahaan kami pada triwulan keempat",
    "instructions": "Susun arahan kampanye masuk pasar (GTM) yang bisa dijalankan.\n\n## Tujuan dan audiens\nSatu sasaran bisnis utama, persona atau segmen pelanggan ideal (ICP), dan pemicu pembelian atau masalah utama.\n\n## Pemosisian dan pesan utama\nSatu kalimat posisi, judul pemikat, dan 3 bukti berdasarkan fakta produk.\n\n## Bauran kanal dan materi kreatif\nTabel berisi kanal (web, email, sosial, acara, dukungan penjualan), aset, ajakan bertindak (CTA), dan penanggung jawab.\n\n## KPI dan pengukuran\nMetrik konversi utama, sinyal awal keterlibatan, metode atribusi, acuan dan target (“Belum ditentukan” jika tidak tersedia).\n\n## Jadwal dan daftar peluncuran\nTonggak dari finalisasi naskah hingga peluncuran dan evaluasi. Jangan mengarang kutipan pelanggan atau klaim perbandingan yang belum terbukti."
  },
  "competitive-battlecard": {
    "name": "Kartu perbandingan pesaing",
    "description": "Untuk membuat kartu persaingan, perbandingan pesaing, panduan menang atau kalah, atau tanggapan keberatan.",
    "outcomeSummary": "Kartu penjualan berisi kekuatan dan kelemahan, tanggapan, pertanyaan penggali, dan bukti terverifikasi.",
    "examplePrompt": "@Kartu perbandingan pesaing buat kartu penjualan yang membandingkan platform kita dengan pesaing X",
    "instructions": "Buat kartu ringkas siap pakai hanya dari fakta terverifikasi.\n\n## Profil dan posisi pesaing\nKeunggulan, segmen sasaran, model harga bila terdokumentasi, serta cara mereka menyaingi kita.\n\n## Perbandingan langsung\nMatriks jujur berisi **keunggulan kita**, **kekuatan mereka**, dan **hal setara** agar penjual tidak terkejut.\n\n## Naskah tanggapan\nUntuk 3–5 klaim atau keberatan utama, susun tanggapan **Akui → Ubah sudut pandang → Buktikan**.\n\n## Pertanyaan penggali\nTulis 3–5 pertanyaan terbuka yang secara alami memperlihatkan batasan pesaing pada keamanan, TCO, keterikatan, atau penerapan.\n\n## Bukti dan verifikasi\nGunakan hanya kisah pelanggan atau tolok ukur terverifikasi. Tandai klaim belum terbukti dengan “[VERIFIKASI: …]” dan hindari rumor yang menjatuhkan."
  },
  "kpi-anomaly-analysis": {
    "name": "Analisis anomali KPI dan metrik",
    "description": "Untuk mendiagnosis penurunan KPI, lonjakan metrik, anomali konversi, selisih pendapatan, atau fluktuasi dasbor.",
    "outcomeSummary": "Periksa mutu data, lalu segmen dan corong, faktor eksternal dan musiman, peringkat hipotesis, serta kueri verifikasi.",
    "examplePrompt": "@Analisis anomali KPI dan metrik cari tahu mengapa aktivasi mingguan turun 18% pada hari Selasa",
    "instructions": "Selidiki lonjakan atau penurunan secara sistematis tanpa terburu-buru menyimpulkan.\n\n## 1. Definisi anomali dan pemeriksaan mutu data lebih dahulu\nNyatakan definisi tepat, acuan, perubahan teramati, besaran, dan waktu. Sebelum menyimpulkan ada pergeseran bisnis, cek gangguan pelacakan, keterlambatan ETL atau jalur data, perubahan skema atau definisi, lalu lintas bot, dan perubahan penyebut.\n\n## 2. Uraian segmen dan corong\nUraikan selisih berdasarkan dimensi paling informatif (kanal akuisisi, wilayah, platform atau perangkat, tingkat pelanggan, kohor, dan tahap corong) untuk menilai dampak luas atau lokal.\n\n## 3. Rilis internal dan faktor luar atau musiman\nCocokkan peluncuran terbaru, perubahan harga atau kampanye, siklus tagihan, hari libur, dan pola hari dalam pekan.\n\n## 4. Peringkat hipotesis dan verifikasi\nUrutkan 2–4 hipotesis menurut kemungkinan dan dampak. Untuk tiap hipotesis berikan kueri SQL, pemeriksaan dasbor, atau kueri log yang tepat untuk membuktikan atau membantahnya serta penanggung jawab tindak lanjut segera. Pisahkan temuan pasti dari hipotesis terbuka."
  }
} satisfies SkillTemplatePack;
