# EasyWorship `.ews` test fixtures

- `test1.ews`: a genuine EasyWorship 5 schedule file (2.7 KB), copied 2026-10-22 from the project
  owner's real-world test documents (`~/Documents/OpenSanctuary-test-docs`, see docs/workflow.md,
  "Real-world test documents") with their permission to commit it. One song: the Danish harvest
  hymn "Vi pløjed og vi så'de" by Matthias Claudius (1782), in the public domain; its song number
  field (EasyWorship's CCLI number) reads "Den Danske". Used by
  `test_ews_import_of_a_real_easyworship_5_schedule` (`tests/core_tests/importers.rs`). The same
  file is in OpenLP's test resources (`tests/resources/songs/easyworship/test1.ews`, identical bytes).

  Layout: see `src/storage/ews_schedule.rs`. In short, the header string "EasyWorship Schedule File
  Version    5", the entry count as an i32 at 56 and the record size as an i16 at 60 (1816), the
  records from 62 on (Windows-1252 C strings: title at +0, author at +307, copyright at +358, song
  number at +1410; a pointer to the entry's content at +800), and after all the records each entry's
  content: an i32 length and zlib-compressed RTF holding the words, with "Verse 1" / "Chorus" lines
  naming the sections. With one entry the content happens to follow the record directly, which is
  why the old reader worked for this file and no schedule with more than one item.
