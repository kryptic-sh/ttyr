# UTF-8 mouse reports are read as X10's

2026-12-23

A UTF-8 mouse report (1005) is read as X10's. A position that takes two bytes
comes out wrong and leaves bytes that are read as typed keys. No ttyr command
turns 1005 on; a program would write it itself. Found by reading; not run.

Closing this takes reading or refusing 1005's form.
