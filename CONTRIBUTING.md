**English** · [Türkçe](#türkçe)

# Contributing to Veyra

1. For ordinary bugs, include the app and Windows versions, selected task, expected result and actual result. For security concerns, follow the [private reporting guidance](./SECURITY.md).
2. Fork the repository and create a branch for one focused change.
3. When adding a task, update its number, plan selection, privilege requirements, both interface languages and both README tables.
4. Run `cargo test --locked` and `cargo build --release --locked` on Windows. Use disposable test data for file operations.
5. Explain what changed, how you tested it and what remains untested. Do not include personal logs or generated binaries in your pull request.

---

## Türkçe

# Katkıda bulunma

1. Normal hatalar için sürüm, Windows sürümü, seçilen işlem ve beklenen/gerçekleşen sonucu belirtin. Güvenlik konuları için [özel bildirim yolunu](./SECURITY.md) izleyin.
2. Fork üzerinde ayrı bir dal açın. Bir değişiklik isteğini tek konuya ayırın.
3. Yeni bir adım eklerken sıra numarasını, plan seçimlerini, yetki gereksinimini, iki dilde açıklamayı ve ana belgedeki işlem tablosunu birlikte güncelleyin.
4. Windows üzerinde `cargo test --locked` ve `cargo build --release --locked` çalıştırın. Dosya testlerinde yalnızca test için oluşturulmuş geçici veriler kullanın.
5. Pull request açıklamasında neyin değiştiğini, nasıl denediğinizi ve test etmediğiniz durumları belirtin. Kişisel günlükleri ve derleme çıktılarını eklemeyin.
