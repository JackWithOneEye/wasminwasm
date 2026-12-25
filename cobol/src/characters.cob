       IDENTIFICATION DIVISION.
       PROGRAM-ID. countCharacters.

       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  i                   BINARY-LONG UNSIGNED.
       01  upper-count         BINARY-LONG UNSIGNED.
       01  lower-count         BINARY-LONG UNSIGNED.
       01  number-count        BINARY-LONG UNSIGNED.
       01  special-count       BINARY-LONG UNSIGNED.
       01  upper-text          PIC Z(9)9.
       01  lower-text          PIC Z(9)9.
       01  number-text         PIC Z(9)9.
       01  special-text        PIC Z(9)9.

       LINKAGE SECTION.
       01  input-size          BINARY-LONG UNSIGNED.
       01  input-text.
           05  input-byte      PIC X OCCURS UNBOUNDED
                               DEPENDING ON input-size.
               88  is-upper    VALUES "A" THRU "Z".
               88  is-lower    VALUES "a" THRU "z".
               88  is-number   VALUES "0" THRU "9".
      *        The 2nd to 4th byte of a UTF-8 character.
               88  is-continuation VALUES X"80" THRU X"BF".
       01  output-text         PIC X(200).
       01  output-size         BINARY-LONG UNSIGNED.

       PROCEDURE DIVISION USING input-text input-size
                                output-text output-size.
           MOVE 0 TO upper-count lower-count
                     number-count special-count

           PERFORM VARYING i FROM 1 BY 1 UNTIL i > input-size
               EVALUATE TRUE
                   WHEN is-upper(i)        ADD 1 TO upper-count
                   WHEN is-lower(i)        ADD 1 TO lower-count
                   WHEN is-number(i)       ADD 1 TO number-count
                   WHEN is-continuation(i) CONTINUE
                   WHEN OTHER              ADD 1 TO special-count
               END-EVALUATE
           END-PERFORM

           MOVE upper-count   TO upper-text
           MOVE lower-count   TO lower-text
           MOVE number-count  TO number-text
           MOVE special-count TO special-text

           MOVE 1 TO output-size
           STRING "your input contains "
                  FUNCTION TRIM(upper-text)   " upper case letters, "
                  FUNCTION TRIM(lower-text)   " lower case letters, "
                  FUNCTION TRIM(number-text)  " numbers, and "
                  FUNCTION TRIM(special-text) " special characters"
                  DELIMITED BY SIZE
                  INTO output-text WITH POINTER output-size
           SUBTRACT 1 FROM output-size
           GOBACK.
