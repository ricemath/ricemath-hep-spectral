identification division.
program-id. smoke.
data division.
working-storage section.
copy HSDETAIL.
copy HSTYPES.
copy HSTYPES32.
01 x comp-2 value 0.5.
01 xf comp-1 value 0.5.
01 r comp-2.
01 rff comp-1.
01 st binary-long.
procedure division.
    move 0 to hs-langaus-location
    move 1 to hs-langaus-width
    move 0.5 to hs-langaus-sigma
    call "hs_langaus_pdf" using by value x by reference hs-langaus r hs-detail returning st
    display st " " r
    move 0 to hs32-langaus-location
    move 1 to hs32-langaus-width
    move 0.5 to hs32-langaus-sigma
    call "hs_langaus_pdf_f32" using by value xf by reference hs32-langaus rff hs-detail returning st
    display st " " rff
    stop run.
