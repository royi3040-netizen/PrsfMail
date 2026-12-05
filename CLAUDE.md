# PrsfMail — הוראות קבועות

PrsfMail היא הגרסה של רועי ל־MailCraft (`UCS-Care-Group/mailcraft`): עברית, כיוון ממשק, השם PrsfMail ובנייה ב־PrsfCompilation.
רועי לא מתכנת: Claude עושה את כל העבודה ומסביר בעברית פשוטה.

## המבנה
- קוד MailCraft נמצא ב־`source/mailcraft` (עם ה־`AGENTS.md` שלו: מבנה, פקודות ובדיקות).
- הבנייה ב־PrsfCompilation: `.prsfcompilation.json`, `packaging/prsfcompilation/`.

## גיבוי השינויים — junk (חובה)
- **רק השינויים** שלנו נשמרים במאגר `royi3040-netizen/junk`, בתיקייה `PrsfMail/`.
- **אחרי כל שינוי כאן:** commit + push ל־main, ואז ב־junk:
  `python3 tools/update_changes.py PrsfMail <הנתיב למאגר הזה>`, סעיף ב־`PrsfMail/CHANGES.md` אם זה נושא חדש, commit + push.
- גרסה חדשה של MailCraft ממזגים לפי `PrsfMail/CLAUDE.md` ב־junk (רק תגיות רשמיות, בענף `update-X.Y.Z`).

## כללים קבועים
- ישר ל־main (לא PR), אלא אם רועי ביקש אחרת.
- שפה וכיוון ממשק נפרדים.
- אין הודעה על עדכונים ואין בדיקה לבד; רק "בדיקת עדכונים" באודות, כשלוחצים. לא מורידה ולא מתקינה.
- לא בונים EXE ולא מריצים בנייה מלאה אלא אם רועי ביקש.
- אין סיסמאות או פרטי חשבונות דואר בקוד.
