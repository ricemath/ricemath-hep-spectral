identification division.
program-id. smoke.
data division.
working-storage section.
copy HSDETAIL.
copy HSTYPES replacing ==:USE:== by ==COMP-2== leading ==:P:== by ==D-==.
copy HSTYPES replacing ==:USE:== by ==COMP-1== leading ==:P:== by ==F-==.
01 x comp-2 value 0.5.
01 xf comp-1 value 0.5.
01 r comp-2.
01 rf comp-1.
01 st binary-long.
procedure division.
    move 0 to d-langaus-location
    move 1 to d-langaus-width
    move 0.5 to d-langaus-sigma
    call "hs_langaus_pdf" using by value x by reference d-langaus r hs-detail returning st
    display st " " r
    move 0 to f-langaus-location
    move 1 to f-langaus-width
    move 0.5 to f-langaus-sigma
    call "hs_langaus_pdf_f32" using by value xf by reference f-langaus rf hs-detail returning st
    display st " " rf
    stop run.
