// checked solution with
// https://github.com/HHMagnus/AdventOfCode2026/blob/master/src/bin/day7.rs
// then discovered was wrong because of an extra " " after ","

use aoc2026::input_reader;
use itertools::Itertools;
use regex::{self, Regex};
use std::{
    collections::{HashMap, HashSet},
    io::BufRead,
    iter::once,
    println, vec,
};

macro_rules! line {
    ($A:ident is at $x:literal,$y:literal) => {
        fn $A() -> [i32; 2] {
            [$x, $y]
        }
    };
    ($B:ident is $x:literal,$y:literal from $A:ident) => {
        fn $B() -> [i32; 2] {
            let [x_from, y_from] = $A();
            [$x + x_from, y_from + $y]
        }
    };
    ($D:ident is between $E:ident and $B:ident) => {
        fn $D() -> [i32; 2] {
            let [x_e, y_e] = $E();
            let [x_b, y_b] = $B();
            assert!((x_b + x_e) % 2 == 0);
            assert!((y_b + y_e) % 2 == 0);
            [(x_b + x_e) / 2, (y_b + y_e) / 2]
        }
    };
}

fn main() {
    line!(TQGKJ is 160,-5 from SK);
    line!(HJRJ is at 15197,14126);
    line!(SSBB is at 17788,15540);
    line!(BPTJJS is between HJP and NGRH);
    line!(MPM is at 16471,14892);
    line!(PCPV is at 18521,14680);
    line!(HQSSC is at 18254,15126);
    line!(KQQF is -271,78 from MTBPK);
    line!(THJRD is at 15890,13302);
    line!(BNRK is 400,-183 from D);
    line!(H is 266,19 from MNW);
    line!(RHTK is at 16505,13347);
    line!(MK is at 16511,13544);
    line!(KBCC is at 15206,15061);
    line!(GG is -125,-441 from GCKHRG);
    line!(SHOVEL is -107,41 from PBBWV);
    line!(FB is at 18475,14868);
    line!(WBW is at 16936,15165);
    line!(BRPCT is between KPJRRN and BPTJJS);
    line!(SK is at 13696,14922);
    line!(GQ is at 18304,14441);
    line!(HNGG is at 17338,15908);
    line!(CKTM is 103,-199 from T);
    line!(JMBG is at 16626,13637);
    line!(PRN is between R and STHV);
    line!(RDTFN is at 16556,13443);
    line!(HJP is between GQ and VN);
    line!(CTTNS is between C and G);
    line!(VW is at 17257,15477);
    line!(GPRFF is between TVQT and JPGDNT);
    line!(STHV is at 18465,14805);
    line!(HJQS is 156,-335 from BKR);
    line!(THJTB is at 16690,14884);
    line!(FBD is -133,102 from GDVDN);
    line!(FFJGQH is at 18766,14495);
    line!(RSCP is between SDH and KTJDV);
    line!(TBS is between NT and FQKBFK);
    line!(RHR is at 17037,15704);
    line!(VH is at 17146,15040);
    line!(DWMPBB is at 15252,13462);
    line!(CB is at 17304,16269);
    line!(QKC is at 16587,15218);
    line!(MKP is between VTDP and QJTM);
    line!(SVQP is between JKPH and HNGG);
    line!(VN is at 18742,14653);
    line!(HPQHB is 109,-64 from HQSSC);
    line!(FC is between J and GWGMSF);
    line!(JKHGK is between WJSWJ and KPNSQJ);
    line!(KBHFC is 266,-39 from DRR);
    line!(CMWHW is -180,-118 from VSFCKN);
    line!(HCNQQQ is at 14941,13868);
    line!(CPD is at 15307,14309);
    line!(VNN is between RVPQ and RSCP);
    line!(R is at 18429,15431);
    line!(TBHSSW is between RMDB and B);
    line!(QVHPSV is between RGGGFV and KJMCMQ);
    line!(QCJSM is at 17215,16067);
    line!(KJHRQ is at 15539,14804);
    line!(NFKSM is at 16652,15245);
    line!(TR is at 17122,13891);
    line!(MJFTHT is -135,84 from W);
    line!(HDVQSQ is at 17055,15630);
    line!(N is 212,79 from BRPCT);
    line!(HWDDV is between WRK and VTWMGS);
    line!(VPPR is 221,64 from NFRSH);
    line!(JJGQKJ is between JKHGK and KC);
    line!(TKGC is at 15123,13985);
    line!(NT is at 17249,15455);
    line!(QWD is between SJCKS and VPHQP);
    line!(MT is at 15235,14509);
    line!(WRK is 60,-118 from WP);
    line!(MBBDMC is at 14984,14913);
    line!(W is between RGGQQJ and Q);
    line!(NFRSH is between MPM and QKC);
    line!(TPMKKC is 263,171 from WMJCTV);
    line!(RGGQQJ is between CKTM and HCD);
    line!(JG is at 16808,16468);
    line!(FNJB is at 14087,14848);
    line!(KSFJ is between TK and SSBB);
    line!(WCNSN is -75,-18 from QMJJ);
    line!(WFSBV is at 15527,13415);
    line!(WMJCTV is at 17033,14512);
    line!(NGPK is between RHR and HDVQSQ);
    line!(FVCJK is at 15966,14831);
    line!(HWJNC is at 16806,14936);
    line!(BKR is at 16106,12732);
    line!(QPMFM is 32,-67 from CPD);
    line!(TNBJN is at 15651,13452);
    line!(CGF is between JDHBG and NMMHW);
    line!(HDQGBK is at 15300,14288);
    line!(TRMDCV is at 15804,14651);
    line!(KC is between QMKFR and FWHQ);
    line!(JC is at 16273,14110);
    line!(QG is between FKJRJ and QKHNM);
    line!(RMDB is 89,-181 from TBS);
    line!(RKV is at 15336,13259);
    line!(DRR is at 14710,14696);
    line!(SCGJV is between MSC and H);
    line!(SD is between WMCKBG and MCS);
    line!(FK is at 17285,13626);
    line!(QR is -10,97 from GHW);
    line!(CG is at 15891,14062);
    line!(PSFQPD is at 14353,15305);
    line!(DQSJBP is at 15382,13002);
    line!(BSDFT is 21,-129 from VNN);
    line!(SDCV is between QWD and PNDSRK);
    line!(JM is -78,114 from DJNS);
    line!(BGHV is -71,-31 from FFJGQH);
    line!(JGH is 99,77 from WFSBV);
    line!(VPHQP is between K and QG);
    line!(FQKBFK is 107,127 from MKP);
    line!(G is 326,153 from WDR);
    line!(CCB is -48,68 from SDCV);
    line!(FBKRWM is between VVDQQW and TRMDCV);
    line!(BMBC is at 15319,13461);
    line!(QKHNM is at 17376,15701);
    line!(CTRVWB is at 16801,14126);
    line!(VG is between NCRQCB and NGPK);
    line!(CCHR is at 14331,14848);
    line!(NMMHW is at 18957,14398);
    line!(BPM is at 15599,14993);
    line!(KD is 148,-132 from TV);
    line!(RSG is at 15749,13594);
    line!(RKTSKM is 116,-98 from JG);
    line!(NGRH is at 17849,14649);
    line!(PMS is between HPQHB and PRN);
    line!(MSC is 225,55 from MBWW);
    line!(PBP is at 16103,13101);
    line!(MTBPK is 73,276 from JMBG);
    line!(QKJSF is 160,67 from JHFGD);
    line!(PRMR is at 15345,13973);
    line!(QJTM is 97,377 from JK);
    line!(C is between CGF and BGHV);
    line!(GTH is -283,-28 from RJ);
    line!(BG is -180,46 from QVHPSV);
    line!(JK is -188,-347 from FBD);
    line!(MNW is between JNNQH and TBHSSW);
    line!(JNNQH is between VPPR and BSDFT);
    line!(JWWKST is -106,45 from FNCV);
    line!(DQKKN is at 15006,14512);
    line!(HTR is 112,-197 from JR);
    line!(PC is between JM and GV);
    line!(VTWMGS is between PCPV and VQBRJK);
    line!(JDHBG is at 18657,14718);
    line!(SC is -70,223 from FB);
    line!(JPGDNT is at 13850,15419);
    line!(GDM is 68,-109 from FVCJK);
    line!(RWSS is at 18001,14619);
    line!(KH is at 15030,13618);
    line!(TW is at 16657,13625);
    line!(MCS is between QCJSM and FC);
    line!(CC is between CRRSK and NDMMM);
    line!(JHFGD is at 16660,14169);
    line!(HJR is at 15433,13185);
    line!(FT is at 16964,15603);
    line!(HGKRKN is -130,184 from P);
    line!(D is -246,80 from SCGJV);
    line!(DJNS is between CTTNS and SC);
    line!(VTDP is between PGGDR and WQ);
    line!(QMKFR is at 18057,14850);
    line!(TVQT is at 14006,15615);
    line!(WDR is between PWM and QF);
    line!(FKJRJ is at 17552,15415);
    line!(FWHQ is at 17645,15548);
    line!(PGGDR is between BTDD and CK);
    line!(KPNSQJ is at 17598,14974);
    line!(SDH is at 17016,14671);
    line!(J is 198,159 from SVQP);
    line!(MBWW is between KSFJ and GTH);
    line!(KTJDV is between HWJNC and HC);
    line!(QWHPD is at 17198,15846);
    line!(TG is at 17653,15271);
    line!(GHW is at 16745,13269);
    line!(JKPH is at 17494,15680);
    line!(CKT is between HK and JJGQKJ);
    line!(GDVDN is -188,57 from MPTGJV);
    line!(GV is 159,236 from PMS);
    line!(GCKHRG is 112,37 from PC);
    line!(MPTGJV is at 17452,15390);
    line!(NDMMM is at 16874,13087);
    line!(GTCF is at 15033,14153);
    line!(NCRQCB is between SD and WCKSJ);
    line!(PBBWV is -202,245 from MJFTHT);
    line!(JR is at 15588,13376);
    line!(PNDSRK is -66,-163 from RKTSKM);
    line!(NPDR is at 15171,14582);
    line!(PWM is at 17921,14374);
    line!(CRRSK is at 16162,13105);
    line!(WJSWJ is 335,-90 from WHJ);
    line!(KJMCMQ is 114,-86 from CKT);
    line!(Q is 37,114 from WCNSN);
    line!(KPJRRN is 69,-79 from HWDDV);
    line!(RBS is 74,-3 from TR);
    line!(TK is at 17290,15376);
    line!(VVDQQW is at 15812,14895);
    line!(RTTQ is at 16643,14158);
    line!(WHJ is at 17637,15442);
    line!(B is between CCB and VG);
    line!(CK is between HGKRKN and NFKSM);
    line!(FNCV is at 14444,15099);
    line!(QF is at 18225,14686);
    line!(T is 7,157 from BNRK);
    line!(SRF is at 16237,14295);
    line!(WQ is between CMWHW and M);
    line!(TRJ is at 16486,13442);
    line!(CSBPFJ is between N and GG);
    line!(SMFDP is 141,-15 from JMBG);
    line!(HC is between THJTB and VH);
    line!(NNHB is at 15740,13543);
    line!(QMJJ is -127,225 from CSBPFJ);
    line!(CVPRV is at 15111,14031);
    line!(GHMC is at 15621,13554);
    line!(SJCKS is at 18009,15779);
    line!(GDDFQJ is 195,163 from CC);
    line!(HVNMMP is at 16031,13701);
    line!(WCWDT is at 15679,13259);
    line!(WP is at 18143,14946);
    line!(NSTHJP is between HJR and WCWDT);
    line!(DGTJ is at 14997,14702);
    line!(GSP is at 15596,13370);
    line!(P is at 16860,15083);
    line!(WMCKBG is -103,-276 from CB);
    line!(RVPQ is at 17239,14922);
    line!(DSG is at 14977,14167);
    line!(HCD is -202,98 from BG);
    line!(M is -30,176 from TPMKKC);
    line!(GWGMSF is 178,-129 from QWHPD);
    line!(VQBRJK is at 17917,14892);
    line!(TV is at 15996,13089);
    line!(RGGGFV is -204,111 from RWSS);
    line!(WCKSJ is at 17922,15598);
    line!(K is between FT and WBW);
    line!(MNKP is at 14596,15197);
    line!(VSFCKN is -247,50 from TG);
    line!(BTDD is 24,-183 from VW);
    line!(RJ is at 17384,15608);
    line!(HK is at 18016,15231);

    println!("{:?}", SHOVEL());
}

#[cfg(test)]
mod test {
    use super::*;
    use std::{assert_eq, io};
    use test_case::test_case;

    #[test]
    fn test_example() {
        line!(A is at 10606,13707);
        line!(B is 17,-161 from A);
        line!(C is -91,60 from D);
        line!(E is at 10379,13888);
        line!(SHOVEL is between F and C);
        line!(F is at 9960,13817);
        line!(D is between E and B);
        assert_eq!(SHOVEL(), [10185, 13797]);
    }

    #[test]
    fn test_scope() {
        fn f() -> i32 {
            1
        }
        {
            fn g() -> i32 {
                f()
            }
            fn f() -> i32 {
                2
            }
            assert_eq!(g(), 2);
        }
    }

    #[test]
    fn test_rule() {
        macro_rules! echo {
            ($A:literal) => {
                println!("{}", $A);
            };
        }
        echo!("x");
    }
}
