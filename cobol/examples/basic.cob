*> Apply a pulse filter to two samples. The output is: 2.0 0.5
identification division.
program-id. basic.
data division.
working-storage section.
copy HSDETAIL.
copy HSSTATUS.
copy HSTYPES.
01 samples.
   05 sample comp-2 occurs 2.
01 amplitude.
   05 amp-w comp-2 occurs 2.
01 time-w.
   05 time-v comp-2 occurs 2.
01 two binary-double unsigned value 2.
01 st binary-long.
01 shown-first pic 9.9.
01 shown-second pic 9.9.
procedure division.
    move 2.0 to sample(1)
    move -0.5 to sample(2)
    move 1.0 to amp-w(1)
    move 0.0 to amp-w(2)
    move 0.0 to time-v(1)
    move -1.0 to time-v(2)
    call "hs_apply_filter" using by reference samples by value two by reference amplitude
        by value two by reference time-w by value two by reference hs-pair hs-detail returning st
    if st not = HS-OK
        display "error " st " " function trim(hs-name) " " function trim(hs-reason)
        move 1 to return-code
        stop run
    end-if
    compute shown-first rounded = hs-pair-first
    compute shown-second rounded = hs-pair-second
    display shown-first " " shown-second
    stop run.
