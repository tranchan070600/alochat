# Fix: Prominent unread tab badges

- **Applied**: 2026-12-10
- **Status**: applied

Primary-filter labels and counts are rendered separately. Positive counts use the same red badge and white count as conversation rows; zero is hidden and 99+ uses the existing badge renderer. Full counts remain in the accessibility label. Selected styling, horizontal scrolling and reselect-to-top behavior are preserved.

The navigation fixture includes the user's two conversations × two unread messages = Khác badge 4. Tests disable unrelated sticker suggestions and validate legitimate debounced draft persistence instead of incorrectly treating every background command as navigation.
