//! catala-examples' asp/aide_fibre, transpiled by catala2rustala (PR 25)
//! from tests/test_aide_fibre.catala_fr with `--modules`, at
//! CatalaLang/catala-examples HEAD of 2026-12-18. The external module
//! Eligibilite_commune is written by hand in Rust below, after its OCaml version.

#![allow(non_snake_case, non_camel_case_types, dead_code, mixed_script_confusables, uncommon_codepoints)]


/// Eligibilite_commune.catala_fr
pub mod eligibilite_commune {
    use rustala::rustala;

    // Hand-written in Rust after catala-examples'
    // asp/aide_fibre/ocaml/Eligibilite_commune.ml: the postal codes of the
    // eligible communes, as listed there.
    use rustala::{Error, Integer};

    #[rustfmt::skip]
    const ELIGIBLE_COMMUNES: &[i64] = &[
        1000, 1310, 1310, 1370, 1600, 2300, 2320, 2200, 2480, 2360, 2300, 2270,
        2300, 2300, 2880, 2240, 2680, 2300, 2200, 2300, 2880, 2570, 2880, 2300,
        2330, 2680, 2330, 2650, 2480, 2350, 2220, 2360, 2360, 2690, 2000, 2520,
        2650, 2700, 2270, 2350, 2300, 2480, 2880, 2880, 2860, 2220, 2880, 2860,
        2220, 2300, 2540, 2720, 2880, 2700, 2720, 2650, 2000, 2840, 2330, 2330,
        2250, 2270, 2330, 2100, 2210, 2200, 2400, 2300, 2880, 2400, 2860, 2300,
        2300, 2350, 2860, 2440, 2240, 2110, 2240, 2330, 2300, 2100, 2300, 2240,
        2880, 2300, 2110, 2000, 2320, 2350, 2840, 2210, 2300, 2300, 2880, 4250,
        4250, 4250, 4250, 4140, 4140, 5190, 5190, 5130, 5190, 6800, 6320, 6480,
        6210, 6570, 6590, 6710, 6140, 6270, 7410, 7410, 7410, 7500, 8130, 8130,
        8400, 8400, 8400, 8220, 8140, 8240, 8240, 8110, 8400, 8400, 8240, 8240,
        8310, 8400, 8200, 8360, 8400, 8300, 8400, 8110, 8350, 8310, 8300, 8210,
        8400, 8270, 8200, 8440, 8200, 8220, 8700, 8220, 8310, 8370, 8360, 8200,
        8440, 8240, 8310, 8110, 8400, 8400, 8300, 8310, 8370, 8400, 8370, 8400,
        8400, 8110, 8430, 8110, 8250, 8400, 8130, 8220, 8400, 8310, 8250, 8400,
        8240, 8250, 8110, 8310, 8370, 8110, 8400, 8220, 8220, 8110, 8310, 8310,
        8360, 8220, 8400, 8200, 8400, 8310, 8240, 8220, 8370, 8160, 8130, 8400,
        8250, 8400, 8300, 8220, 8430, 8240, 8270, 8400, 8110, 8240, 8190, 8400,
        8400, 8240, 8250, 8430, 8370, 8440, 8400, 8350, 8270, 9000, 9700, 9000,
        9000, 9000, 9700, 9700, 9000, 9120, 9120, 9000, 9700, 9700, 9700, 9000,
        9330, 9000, 9000, 9120, 9100, 9000, 9000, 9700, 9700, 9100, 9700, 9120,
        9700, 9340, 10200, 10340, 10220, 10400, 10290, 10130, 10170, 10200, 10200, 10170,
        10290, 10200, 10170, 10120, 10110, 10170, 10400, 10400, 10290, 10190, 10160, 10100,
        10220, 10500, 10160, 10400, 10170, 10190, 10290, 10140, 10200, 11600, 11700, 11800,
        11260, 11160, 11700, 11300, 11200, 11260, 11200, 11800, 11600, 11500, 11200, 11480,
        11160, 11200, 11200, 11800, 11220, 11200, 11500, 11360, 11300, 11600, 11200, 11200,
        11160, 11510, 11600, 11600, 11360, 13260, 13600, 13790, 13600, 13830, 14280, 14970,
        14112, 14550, 14610, 14610, 14610, 14200, 14920, 14970, 14280, 14280, 14610, 16110,
        16140, 16560, 16130, 16120, 16460, 16560, 16140, 16120, 16120, 16120, 16120, 16100,
        16110, 16260, 16230, 16290, 16140, 16140, 16200, 16380, 16460, 16370, 16100, 16560,
        16330, 16200, 16290, 16170, 16220, 16220, 16230, 16140, 16200, 16130, 16130, 16200,
        16140, 16380, 16290, 16200, 16100, 16230, 16200, 16140, 16230, 16140, 16230, 16380,
        16110, 16100, 16370, 16200, 16140, 16220, 16120, 16230, 16200, 16140, 16220, 16110,
        16140, 16110, 16110, 16310, 16170, 16230, 16170, 16130, 16460, 16570, 16380, 16230,
        16170, 16130, 16120, 16130, 16200, 16260, 16200, 16140, 16460, 16330, 16170, 16460,
        16140, 16330, 16120, 16220, 16230, 16330, 16220, 16330, 16110, 17400, 17530, 17400,
        17770, 17770, 17770, 17800, 17160, 17160, 17490, 17490, 17770, 17160, 17580, 17800,
        17490, 17120, 17160, 17770, 17100, 17130, 17610, 17210, 17130, 17600, 17120, 17210,
        17610, 17470, 17460, 17520, 17330, 17470, 17600, 17670, 17800, 17330, 17400, 17160,
        17100, 17130, 17130, 17160, 17330, 17330, 17800, 17770, 17810, 17400, 17600, 17750,
        17100, 17160, 17160, 17160, 17870, 17111, 17520, 17240, 17160, 17600, 17490, 17490,
        17160, 17570, 17330, 17770, 17160, 17380, 17770, 17490, 17150, 17470, 17470, 17810,
        17210, 17400, 17460, 17160, 17940, 17570, 17770, 17590, 17210, 17430, 17150, 17330,
        17240, 17470, 17770, 17500, 17380, 17740, 17330, 17500, 17520, 17400, 17770, 17400,
        17400, 17330, 17330, 17500, 17200, 17100, 17770, 17490, 17160, 17130, 17350, 17120,
        17460, 17160, 17160, 17390, 17400, 17460, 17640, 17300, 17330, 17770, 17470, 17330,
        17400, 17730, 18120, 18120, 18190, 18290, 18190, 18500, 18340, 18340, 18120, 18400,
        18120, 18500, 18120, 18330, 18330, 18290, 18120, 18400, 18120, 18400, 18400, 18330,
        18500, 18190, 18190, 18500, 18330, 19260, 19190, 19380, 19120, 19320, 19230, 19120,
        19190, 19220, 19430, 19220, 19120, 19510, 19190, 19230, 19120, 19170, 19110, 19500,
        19430, 19370, 19120, 19430, 19500, 19290, 19200, 19120, 19160, 19500, 19350, 19140,
        19500, 19220, 19300, 19300, 19170, 19140, 19140, 19380, 19430, 19170, 19300, 19400,
        19170, 19320, 19500, 19340, 19190, 19550, 19550, 19170, 19160, 19120, 19500, 19210,
        19470, 19320, 19500, 19200, 19510, 19250, 19510, 19190, 19430, 19800, 19290, 19400,
        19300, 19210, 19300, 19160, 19380, 19500, 19120, 19410, 19190, 19300, 19170, 19410,
        19190, 19290, 19260, 19170, 19120, 19430, 19260, 19220, 19300, 19200, 19500, 19380,
        19430, 19210, 19200, 19160, 19200, 19220, 19550, 19170, 19160, 19400, 19220, 19430,
        19500, 19160, 19400, 19320, 19210, 19320, 19170, 19160, 19210, 19200, 19220, 19230,
        19250, 19380, 19200, 19140, 19300, 19510, 19110, 19230, 19160, 19190, 19220, 19430,
        19120, 19290, 19370, 19300, 19170, 19170, 19260, 19230, 19120, 19200, 19170, 19410,
        21400, 21510, 21510, 21110, 21510, 21520, 21250, 21260, 21400, 21560, 21570, 21220,
        21510, 21220, 21170, 21320, 21800, 21320, 21390, 21230, 21110, 21310, 21500, 21400,
        21330, 21540, 21540, 21310, 21150, 21320, 21450, 21110, 21400, 21330, 21350, 21320,
        21400, 21330, 21500, 21910, 21500, 21610, 21510, 21800, 21540, 21560, 21510, 21320,
        21350, 21540, 21850, 21350, 21510, 21320, 21610, 21500, 21800, 21320, 21320, 21400,
        21400, 21350, 21330, 21260, 21350, 21500, 21400, 22160, 22110, 22110, 22340, 22160,
        23200, 23170, 23210, 23210, 23700, 23210, 23260, 23210, 23270, 23220, 23220, 23000,
        23700, 23600, 23800, 23210, 23110, 23700, 23700, 23130, 23800, 23700, 23100, 23260,
        23700, 23480, 23800, 23320, 23450, 23350, 23230, 23130, 23170, 23150, 23700, 23170,
        23150, 23700, 23100, 23260, 23210, 23800, 23300, 23600, 23130, 23130, 23250, 23260,
        23130, 23000, 23150, 23300, 23270, 23500, 23300, 23000, 23130, 23200, 23100, 23260,
        23300, 23260, 23600, 23300, 23800, 23260, 25320, 25440, 25330, 25520, 25270, 25110,
        25520, 25210, 25330, 25210, 25210, 25150, 25640, 25520, 25440, 25360, 25440, 25650,
        25430, 25330, 25500, 25340, 25340, 25110, 25580, 25640, 25170, 25330, 25330, 25340,
        25210, 25110, 25270, 25340, 25200, 25110, 25580, 25620, 25340, 25110, 25440, 25580,
        25650, 25110, 25360, 25210, 25370, 25270, 25330, 25210, 25150, 25580, 25430, 25520,
        25210, 25340, 25640, 25440, 25430, 25520, 25520, 25640, 25430, 25110, 25250, 25680,
        25340, 25430, 25640, 25110, 25110, 25410, 25270, 25110, 25580, 26300, 26450, 26450,
        26160, 26450, 26160, 26300, 26450, 26130, 26300, 27930, 27180, 27930, 27180, 27120,
        27930, 27930, 27930, 27930, 27930, 27930, 27930, 27930, 27930, 27930, 27930, 27930,
        27180, 28700, 28700, 28320, 28300, 28130, 28700, 28700, 28130, 28300, 28210, 28230,
        28320, 28230, 28320, 28320, 28300, 28700, 28130, 28130, 28300, 28700, 28130, 28700,
        28300, 28700, 28700, 28210, 28130, 28130, 28300, 28210, 28130, 28700, 28130, 28130,
        28320, 29820, 29200, 29270, 20167, 20167, 20212, 20212, 20272, 20226, 20100, 20290,
        20224, 20213, 20236, 20100, 20100, 20226, 20218, 20230, 20259, 20215, 20213, 20230,
        20250, 20230, 20213, 20290, 20146, 20230, 20215, 20272, 30250, 30250, 30200, 30160,
        30260, 30420, 30130, 30210, 30920, 30111, 30260, 30500, 30170, 30390, 30390, 30760,
        30410, 30150, 30490, 30210, 30500, 30760, 30500, 30200, 30700, 30200, 30126, 30700,
        30330, 30500, 30250, 30126, 30390, 30250, 31280, 31460, 31440, 31460, 31190, 31840,
        31510, 31870, 31700, 31440, 31340, 31590, 31470, 31340, 31580, 31570, 31490, 31480,
        31460, 31560, 31470, 31460, 31460, 31260, 31180, 31350, 31110, 31160, 31280, 31460,
        31460, 31360, 31150, 31380, 31110, 31590, 31380, 31510, 31110, 31190, 31160, 31210,
        31190, 31390, 31870, 31190, 31600, 31180, 31370, 31590, 31220, 31340, 31230, 31460,
        31580, 31510, 31340, 31220, 31390, 31460, 31290, 31460, 31260, 31530, 31190, 31340,
        31280, 31380, 31140, 31510, 31260, 31380, 31380, 31460, 31110, 31380, 31510, 31140,
        31130, 31220, 31370, 31110, 31110, 31460, 31130, 31310, 31380, 31430, 31180, 31140,
        31590, 31220, 31590, 31290, 31230, 31460, 31220, 31110, 31290, 31570, 31810, 31480,
        31860, 31340, 31260, 33240, 33230, 33710, 33340, 33290, 33370, 33124, 33240, 33190,
        33660, 33550, 33390, 33430, 33540, 33710, 33340, 33430, 33370, 33540, 33185, 33190,
        33640, 33124, 33850, 33190, 33670, 33540, 33410, 33190, 33340, 33670, 33660, 33160,
        33340, 33190, 33540, 33580, 33390, 33920, 33390, 33540, 33490, 33240, 33660, 33710,
        33540, 33920, 33320, 34150, 34380, 34230, 34150, 34760, 34230, 34420, 34230, 34230,
        34230, 34150, 34725, 34150, 34230, 34725, 34230, 34230, 35000, 35000, 35000, 35000,
        35000, 35000, 35000, 35000, 36300, 36500, 36700, 36700, 36290, 36250, 36300, 36500,
        36500, 36320, 37510, 37130, 37130, 37420, 37130, 37520, 37420, 37540, 37510, 38600,
        38120, 38120, 38360, 38170, 38180, 39120, 39130, 39130, 39120, 39130, 39570, 39570,
        39110, 39570, 39240, 39120, 39570, 39240, 39100, 39120, 39130, 39270, 39260, 39270,
        39570, 39570, 39570, 39130, 39130, 39130, 39240, 39570, 40090, 40280, 40090, 40100,
        40290, 40180, 40270, 40270, 40250, 40290, 40180, 40290, 40380, 40380, 40090, 40360,
        40380, 40180, 41130, 41120, 41120, 41130, 41260, 41130, 41500, 41120, 41000, 41350,
        41130, 42820, 42370, 42130, 42330, 42510, 42600, 42210, 42130, 42210, 42560, 42510,
        42260, 42440, 42130, 42600, 42600, 42440, 42110, 42170, 42440, 42600, 42310, 42380,
        42940, 42560, 42140, 42560, 42110, 42110, 42840, 42120, 42120, 42360, 42460, 42210,
        42310, 42330, 42130, 42600, 42360, 42110, 42560, 42210, 42130, 42110, 42560, 42130,
        42155, 42600, 42600, 42380, 42600, 42130, 42210, 42130, 42560, 42560, 42110, 42840,
        42380, 42600, 42360, 42130, 42600, 42510, 42510, 42640, 42370, 42440, 42120, 42155,
        42310, 42990, 42360, 42120, 42380, 42120, 42590, 42110, 42110, 42155, 42600, 42370,
        42340, 42600, 42810, 42310, 42890, 42510, 42130, 42370, 42210, 42110, 42310, 42940,
        42540, 42160, 42114, 42210, 42111, 42130, 42110, 42990, 42610, 42640, 42370, 42370,
        42440, 42155, 42560, 42590, 42990, 42210, 42130, 42155, 42122, 42680, 42620, 42110,
        42330, 42600, 42370, 42640, 42130, 42120, 42110, 42110, 42560, 42130, 42210, 42310,
        42550, 42110, 42111, 42340, 42340, 42600, 42155, 42310, 43160, 43100, 43160, 43250,
        43100, 43500, 43250, 43100, 43390, 44410, 44420, 44420, 44350, 44420, 45400, 45450,
        45760, 45470, 45470, 45760, 46140, 46140, 46090, 46400, 46230, 46600, 46230, 46130,
        46110, 46160, 46140, 46100, 46240, 46100, 46110, 46700, 46140, 46310, 46260, 46360,
        46230, 46600, 46600, 46230, 46090, 46130, 46300, 46100, 46090, 46600, 46700, 46310,
        46400, 46250, 46300, 46130, 46130, 46210, 46250, 46700, 46700, 46200, 46200, 46220,
        46200, 46210, 46100, 46260, 46100, 46160, 46200, 46250, 46230, 46240, 46600, 46140,
        46310, 46100, 46250, 46130, 46130, 46700, 46200, 46260, 46360, 46310, 46310, 46210,
        46260, 46400, 46400, 46700, 46130, 46100, 46140, 46360, 46200, 46240, 46130, 46110,
        46260, 46700, 46200, 49360, 49340, 49280, 49340, 49360, 49280, 49360, 49360, 49340,
        50310, 50310, 50310, 50410, 50410, 50410, 50310, 50420, 51270, 51270, 51270, 51330,
        51340, 51300, 51300, 51260, 51500, 51270, 51370, 51700, 51260, 51330, 51270, 51260,
        51270, 51260, 51230, 51400, 51260, 51470, 51140, 51300, 51170, 51300, 51300, 51500,
        51170, 51170, 51260, 51500, 51270, 51300, 51210, 51700, 51170, 51500, 51500, 51270,
        51260, 51300, 52400, 52500, 52360, 52600, 52320, 52360, 52400, 52400, 52000, 52600,
        52400, 52400, 52000, 52140, 52400, 52100, 52400, 52140, 52320, 52400, 52400, 52400,
        52000, 52400, 53940, 53300, 53240, 53210, 53440, 53170, 53230, 53400, 53700, 53160,
        53350, 53440, 53170, 53440, 53170, 53240, 53800, 53960, 53370, 53350, 53420, 53470,
        53640, 53370, 53160, 53810, 53300, 53950, 53440, 53230, 53150, 53250, 53400, 53250,
        53800, 53230, 53230, 53250, 53700, 53700, 53170, 53540, 53400, 53260, 53350, 53260,
        53540, 53370, 53440, 53300, 53250, 53160, 53640, 53640, 53110, 53970, 53160, 53250,
        53160, 53200, 53110, 53540, 53000, 53140, 53400, 53700, 53950, 53210, 53250, 53440,
        53200, 53400, 53500, 53240, 53970, 53640, 53250, 53400, 53970, 53140, 53260, 53360,
        53400, 53140, 53360, 53370, 53110, 53640, 53350, 53390, 53170, 53470, 53250, 53390,
        53700, 53940, 53140, 53140, 53170, 53390, 53300, 53700, 53240, 53240, 53240, 53110,
        53480, 53300, 53110, 53700, 53800, 53350, 53370, 53540, 53400, 53800, 53160, 53800,
        53390, 53360, 53210, 53110, 53160, 53500, 53700, 53250, 54115, 54450, 54450, 54385,
        54450, 54450, 54115, 54450, 54290, 54450, 54450, 54930, 54110, 54450, 54450, 54290,
        54360, 54115, 54930, 54450, 54390, 54450, 54450, 54115, 54120, 54290, 54450, 54450,
        54180, 54450, 54450, 54740, 54290, 54290, 54360, 54540, 54450, 54450, 54450, 54120,
        54115, 54425, 54450, 54120, 54450, 54450, 54360, 54290, 54290, 54450, 54420, 54280,
        54115, 54115, 54115, 54500, 54120, 54450, 54450, 55800, 55120, 55110, 55120, 55120,
        55120, 55120, 55800, 55270, 55110, 55120, 55120, 55110, 55120, 55120, 55800, 55270,
        55270, 55800, 55120, 55800, 55120, 55800, 55800, 55120, 55120, 55800, 55800, 55110,
        55270, 55800, 55800, 56610, 56130, 56130, 56450, 56780, 56840, 56880, 56250, 56860,
        56250, 56450, 56250, 56190, 57580, 57170, 57580, 57640, 57380, 57580, 57590, 57220,
        57260, 57580, 57530, 57580, 57670, 57260, 57220, 57930, 57260, 57260, 57340, 57220,
        57565, 57340, 57170, 57365, 57580, 57220, 57640, 57340, 57170, 57580, 57590, 57530,
        57220, 57530, 57260, 57340, 57220, 57400, 57260, 57590, 57810, 57530, 57580, 57590,
        57670, 57590, 57260, 57170, 57480, 57260, 57260, 57260, 57690, 57670, 57170, 57590,
        57580, 57630, 57400, 57220, 57690, 57580, 57400, 57510, 57220, 57380, 57510, 57400,
        57590, 57400, 57580, 57340, 57260, 57670, 57670, 57170, 57590, 57380, 57530, 57380,
        57670, 57630, 57530, 57670, 57220, 57590, 57630, 57260, 57220, 57670, 57670, 57565,
        57220, 57220, 57170, 57590, 57590, 57220, 57530, 57590, 57170, 57510, 57510, 57340,
        57260, 57220, 57580, 57510, 57260, 57530, 57400, 57400, 57530, 57530, 57170, 57260,
        57380, 57580, 57590, 57670, 57340, 57220, 57580, 57260, 57690, 57530, 57340, 57580,
        57590, 57580, 57170, 57260, 58190, 58160, 58220, 58190, 58190, 58220, 58200, 58190,
        58200, 58310, 59268, 59144, 59580, 59493, 59151, 59165, 59570, 59129, 59400, 59266,
        59554, 59570, 59360, 59530, 59540, 59730, 59550, 59157, 59570, 59570, 59980, 59540,
        59570, 59217, 59268, 59190, 59111, 59222, 59217, 59870, 59730, 59490, 59137, 59213,
        59217, 59244, 59360, 59360, 59217, 59540, 59191, 59400, 59225, 59258, 59222, 59268,
        59176, 59127, 59580, 59530, 59169, 59171, 59400, 59295, 59155, 59550, 59179, 59570,
        59267, 59550, 59157, 59222, 59530, 59268, 59144, 59360, 59570, 59151, 59138, 59191,
        59294, 59190, 59530, 59247, 59190, 59570, 59980, 59266, 59111, 59171, 59570, 59540,
        59144, 59167, 59550, 59259, 59111, 59191, 59530, 59182, 59570, 59530, 59127, 59870,
        59159, 59238, 59550, 59252, 59241, 59176, 59172, 59980, 59360, 59570, 59234, 59370,
        59360, 59225, 59182, 59227, 59190, 59218, 59293, 59360, 59400, 59159, 59570, 59360,
        59162, 59295, 59146, 59218, 59360, 59190, 59288, 59144, 59550, 59185, 59530, 59360,
        59980, 59159, 59870, 59277, 59550, 59730, 59258, 59281, 59188, 59360, 59292, 59670,
        59730, 59360, 59188, 59570, 59218, 59227, 59400, 59730, 59490, 59270, 59570, 59141,
        59980, 59218, 59730, 59271, 59188, 59142, 59870, 59127, 59190, 59400, 59870, 59144,
        59870, 59252, 59139, 59111, 60170, 60150, 60280, 60150, 60150, 60150, 60490, 60150,
        60150, 60150, 60150, 60150, 61200, 61200, 61300, 61200, 61300, 61270, 61200, 61570,
        61300, 61300, 61300, 61300, 61200, 61200, 61300, 62143, 62149, 62138, 62620, 62156,
        62200, 62149, 62149, 62138, 62156, 62118, 62149, 62128, 62138, 62156, 62182, 62620,
        62840, 62118, 62980, 62118, 62480, 62156, 62113, 62980, 62138, 62156, 63220, 63970,
        63570, 63570, 63450, 63320, 63730, 63450, 63980, 63340, 63570, 63270, 63940, 63730,
        63114, 63320, 63670, 63670, 63630, 63270, 63450, 63450, 63960, 64390, 64400, 64220,
        64320, 64390, 64230, 64390, 64190, 64270, 64800, 64230, 64140, 64800, 64230, 64230,
        64400, 64120, 64190, 64220, 64400, 64320, 64230, 64140, 64300, 64121, 64470, 64450,
        64120, 64800, 64230, 64400, 64800, 64120, 64300, 64230, 64320, 64230, 64780, 64150,
        64450, 65400, 65360, 65390, 65200, 65400, 65200, 65350, 65390, 65690, 65100, 65460,
        65140, 65710, 65130, 65360, 65130, 65330, 65350, 65460, 65350, 65190, 65330, 65350,
        65350, 65350, 65200, 65350, 65350, 65330, 65320, 65150, 65140, 65380, 65310, 65330,
        65350, 65290, 65700, 65320, 65700, 65310, 65400, 65350, 65350, 65100, 65350, 65350,
        65360, 65350, 65500, 65200, 65800, 65490, 65270, 65100, 65350, 65500, 65350, 65330,
        65360, 65500, 65600, 65700, 65430, 65130, 65150, 65700, 65360, 65100, 65150, 66820,
        66500, 66500, 66500, 66820, 66820, 66600, 66210, 66720, 66450, 66240, 66510, 66490,
        66470, 66500, 66500, 67260, 67310, 67800, 67260, 67113, 67160, 67510, 67770, 67310,
        67201, 67550, 67960, 67114, 67640, 67118, 67260, 67260, 67800, 67810, 67270, 67400,
        67450, 67630, 67340, 67380, 67640, 67206, 67450, 67130, 67630, 67130, 67207, 67630,
        67510, 67205, 67160, 67330, 67203, 67510, 67540, 67115, 67140, 67116, 67440, 67340,
        67390, 67290, 67160, 67390, 67350, 67630, 67300, 67160, 67390, 67460, 67220, 67920,
        67440, 67150, 67550, 67610, 67130, 67290, 67470, 67820, 67202, 68600, 68210, 68280,
        68320, 68480, 68480, 68600, 68740, 68210, 68720, 68480, 68210, 68600, 68210, 68740,
        68480, 68480, 68320, 68480, 68480, 68640, 68740, 68600, 68600, 68480, 68480, 68740,
        68128, 68720, 68600, 68600, 68600, 68480, 68320, 68600, 68480, 69400, 69500, 69220,
        69220, 69680, 69740, 69003, 69006, 70110, 70100, 70000, 70000, 70100, 70190, 70000,
        70000, 70210, 70800, 70000, 70700, 70110, 70000, 70100, 70150, 70360, 70190, 70190,
        70000, 70180, 70000, 70150, 71510, 71240, 71350, 71460, 71510, 71700, 71700, 71350,
        71460, 71800, 71360, 71700, 71240, 71700, 71250, 71700, 71250, 71270, 71510, 71270,
        71140, 71490, 71260, 71350, 71350, 71250, 71250, 71350, 71270, 72540, 72540, 72350,
        72290, 72650, 72550, 72350, 72430, 72540, 72540, 72350, 72550, 72290, 72540, 72540,
        72350, 72380, 72540, 72380, 72540, 72540, 72210, 72540, 72380, 72190, 72430, 72430,
        72350, 72540, 72350, 72380, 72380, 72350, 72190, 72430, 72380, 72290, 72430, 72540,
        72290, 72540, 72350, 73000, 73190, 73600, 73000, 74210, 74350, 76920, 76520, 76240,
        76240, 76380, 76520, 76113, 76240, 76520, 76113, 76520, 76800, 76300, 76380, 77910,
        77350, 77350, 77310, 77470, 77910, 77181, 77124, 77190, 77184, 77470, 77910, 77450,
        77000, 77100, 77100, 77350, 77000, 77470, 77100, 77124, 77186, 77124, 77470, 77340,
        77860, 77000, 77680, 77950, 77470, 77950, 77470, 77360, 77910, 77000, 77470, 77124,
        77950, 78770, 78770, 78490, 78910, 78650, 78390, 78490, 78380, 78170, 78340, 78290,
        78990, 78620, 78910, 78490, 78950, 78890, 78770, 78490, 78280, 78760, 78320, 78430,
        78114, 78770, 78490, 78750, 78160, 78780, 78310, 78490, 78320, 78490, 78940, 78360,
        78490, 78640, 78640, 78230, 78370, 78560, 78940, 78210, 78640, 78690, 78650, 78850,
        78770, 78490, 78110, 78490, 78450, 78770, 78640, 78960, 79230, 79210, 79210, 79210,
        79180, 79510, 79210, 79410, 79410, 79000, 79270, 79160, 79230, 80130, 80300, 80300,
        80370, 80130, 80130, 80300, 80500, 80480, 80570, 80620, 80580, 80250, 80620, 80620,
        80390, 80460, 80130, 80370, 80680, 80300, 80620, 80300, 80300, 80600, 80390, 80300,
        80540, 80250, 80620, 80470, 80620, 80130, 80210, 80520, 80132, 82350, 82120, 82100,
        82600, 82800, 82800, 82100, 82100, 82120, 82440, 82170, 82700, 82500, 82160, 82140,
        82700, 82330, 82500, 82120, 82370, 82100, 82160, 82120, 82190, 82500, 82290, 82230,
        82200, 82120, 82500, 82120, 82290, 82440, 82200, 82220, 82130, 82700, 82270, 82270,
        82800, 82160, 82800, 82370, 82170, 82800, 82120, 82160, 82240, 82440, 82100, 82110,
        82300, 82410, 82240, 82120, 82110, 82370, 82700, 82240, 82150, 82370, 82230, 82500,
        82370, 82130, 83840, 83840, 83320, 83260, 83210, 83250, 83190, 83220, 83110, 83690,
        83170, 84500, 84110, 84110, 84410, 84600, 84290, 84840, 84840, 84330, 84430, 84390,
        84550, 84420, 84110, 84600, 84110, 84290, 84110, 84330, 84290, 84390, 84110, 84830,
        84850, 84100, 84110, 84600, 84110, 84150, 84820, 84240, 85190, 85400, 85290, 85170,
        85700, 86530, 86580, 86180, 86530, 86490, 86240, 86240, 86550, 86210, 86530, 87700,
        87240, 87250, 87700, 87340, 87110, 87400, 87310, 87400, 87230, 87250, 87400, 87380,
        87370, 87340, 87350, 87640, 87400, 87310, 87400, 87260, 87380, 87240, 87310, 87420,
        87400, 87260, 87700, 87240, 87700, 87620, 88330, 88500, 88600, 88450, 88700, 88270,
        88700, 88140, 88700, 88270, 88330, 88600, 88200, 88500, 88170, 88170, 88800, 88700,
        88300, 88260, 88270, 88450, 88800, 88500, 88170, 88500, 88270, 88300, 88600, 88270,
        88600, 88150, 88260, 89380, 89290, 89000, 89400, 89113, 89400, 89400, 89770, 89113,
        89400, 89400, 89530, 89400, 89800, 89240, 89300, 89470, 89400, 89210, 89000, 89290,
        89000, 89290, 89240, 89800, 90150, 90200, 90200, 90800, 90400, 90100, 90140, 90800,
        90140, 90100, 90100, 90100, 90100, 90100, 90150, 90160, 90400, 90100, 90110, 90100,
        90100, 90340, 90150, 90100, 90100, 90150, 90100, 90100, 90130, 90150, 90370, 90140,
        90140, 90150, 90100, 90100, 90100, 90800, 90150, 90100, 90300, 90100, 91150, 91670,
        91690, 91410, 91150, 91150, 91690, 91870, 91150, 91880, 91150, 91150, 91440, 91740,
        91150, 91410, 91690, 91150, 91190, 91940, 91690, 91430, 91150, 91780, 91150, 91930,
        91150, 91150, 91410, 91150, 91740, 91150, 91690, 91400, 91190, 91690, 91410, 91780,
        91740, 91720, 91430, 91190, 92270, 92340, 92320, 92170, 93190, 93250, 94220, 94440,
        94880, 94490, 94420, 94510, 94370, 95450, 95510, 95420, 95510, 95420, 95450, 95420,
        95750, 95810, 95000, 95650, 95710, 95640, 95640, 95770, 95420, 95420, 95750, 95710,
        95510, 95420, 95450, 95450, 95830, 95650, 95800, 95610, 95450, 95830, 95420, 95810,
        95450, 95640, 95780, 95640, 95420, 95280, 95450, 95420, 95640, 95420, 95650, 95770,
        95640, 95640, 95000, 95420, 95420, 95520, 95450, 95650, 95780, 95450, 95770, 95510,
        95420, 95310, 95640, 95450, 95450, 95810, 95450, 95490, 95510, 95510, 95450, 95510,
        95420, 97100, 97126, 97170, 97200, 97233, 97310, 97354, 97425, 97414, 97419, 97436,
        97442, 97439, 97441, 97433, 97418,
    ];

    pub fn éligibilité_commune(code_postal_commune: Integer) -> Result<bool, Error> {
        Ok(i64::try_from(code_postal_commune).is_ok_and(|c| ELIGIBLE_COMMUNES.contains(&c)))
    }

    rustala! {
      > Module Eligibilite_commune external
      // > Module Eligibilite_commune externe
      //

      metadata {
      declaration éligibilité_commune
        content boolean
        depends on code_postal_commune content integer
      }
    }
}

/// Aide_travaux_raccordement_fibre_optique.catala_fr
pub mod aide_travaux_raccordement_fibre_optique {
    use rustala::rustala;

    rustala! {
      > Module Aide_travaux_raccordement_fibre_optique
      > Using Eligibilite_commune
      // # Prologue
      //
      // > Module Aide_travaux_raccordement_fibre_optique
      //
      // > Usage de Eligibilite_commune
      //

      metadata {
      declaration structure PersonnePhysique:
        data travaux_dans_maison_individuelle_par_occupant content boolean
        data résidence_principale content boolean
        data code_postal_commune content integer
        data n_a_pas_déjà_bénéficié_de_l_aide content boolean
        data quotient_familial content money
        data échec_de_raccordement_constaté content boolean

      declaration structure Entreprise:
        data chiffre_affaire_dernier_exercice_clos content money
        data nombre_salariés content integer
        data début_activité content date
        data en_liquidation_judiciaire_à_la_date_demande content boolean
        data code_postal_commune content integer
        data n_a_pas_déjà_bénéficié_de_l_aide content boolean
        data échec_de_raccordement_constaté content boolean

      declaration enumeration Demandeur:
        -- PersonnePhysique content PersonnePhysique
        -- Entreprise content Entreprise

      declaration enumeration AmpleurTravaux:
        -- FaibleAmpleur
        -- AmpleurMoyenne
        -- GrosTravaux

      declaration scope CalculAide:
        input demandeur content Demandeur
        input date_achèvement content date
        input date_demande content date
        input ampleur_travaux content AmpleurTravaux
        input montant_facture_raccordement content money

        internal seuil_quotient_familial_article_3_I_5 content money
        internal éligibilité_personne_physique condition
          state article_3_I_1
          state article_3_I_2
          state article_3_I_3
          state article_3_I_4
          state article_3_I_5
          state article_3_I_6
        internal éligibilité_entreprise condition
          state article_3_II_1
          state article_3_II_2
          state article_3_II_3
          state article_3_II_4
          state article_3_II_5
          state article_3_II_6
          state article_3_II_7

        output éligibilité condition
          state temporelle
          state article_3
        output montant content money
          state forfait
          state plafond
      }
      ///
      /// # Décret n° 2025-674 du 18 juillet 2025 instituant une aide à la réalisation des travaux en domaine privé pour le raccordement à un réseau en fibre optique
      ///
      /// ## Article 1 | JORFARTI000051921603
      ///
      /// Il est institué une aide destinée à prendre en charge tout ou partie des coûts
      /// de travaux de raccordement à un réseau de communications électroniques en fibre
      /// optique sur la propriété privée, achevés entre le 1er septembre 2025 et le 31
      /// mai 2027.
      ///

      scope CalculAide:
        rule éligibilité state temporelle
        under condition date_achèvement >= |2025-09-01| and date_achèvement <= |2027-05-31|
        consequence fulfilled
      ///
      /// Cette aide bénéficie dans la limite des crédits disponibles aux personnes
      /// physiques et aux entreprises éligibles.
      ///
      /// ## Article 2 | JORFARTI000051921604
      ///
      /// Au sens du présent décret :
      ///
      /// 1° Le mot : « entreprises » désigne les personnes physiques et les personnes
      /// morales de droit privé résidentes fiscales en France exerçant une activité
      /// économique ;
      ///
      /// 2° Les mots : « personnes physiques » désignent les personnes physiques
      /// résidentes fiscales en France n'exerçant pas une activité économique.
      ///
      /// ## Article 3 | JORFARTI000051921605
      ///
      /// Sont éligibles à l'aide prévue à l'article 1er les personnes physiques et les
      /// entreprises qui répondent aux conditions suivantes à la date de dépôt de la
      /// demande :
      ///

      scope CalculAide:
        rule éligibilité state article_3
        under condition
          éligibilité
          and (
            match demandeur with pattern
            -- PersonnePhysique :
              éligibilité_personne_physique
            -- Entreprise :
              éligibilité_entreprise
          )
        consequence fulfilled
      ///
      /// I. - Pour les personnes physiques :
      ///
      /// 1° Les travaux sont réalisés dans un immeuble à usage d'habitation correspondant
      /// à une maison individuelle au sens de l'article L. 231-1 du code de la
      /// construction et de l'habitation et dont le demandeur est titulaire d'un droit
      /// réel immobilier ou locataire ;
      ///

      scope CalculAide:
        rule éligibilité_personne_physique state article_3_I_1
        under condition (
          match demandeur with pattern
          -- PersonnePhysique content personne_physique :
            personne_physique.travaux_dans_maison_individuelle_par_occupant
          -- Entreprise : false
        )
        consequence fulfilled
      ///
      /// 2° L'immeuble à usage d'habitation concerné constitue la résidence principale du
      /// demandeur ;
      ///

      scope CalculAide:
        rule éligibilité_personne_physique state article_3_I_2
        under condition
          éligibilité_personne_physique
          and (
            match demandeur with pattern
            -- PersonnePhysique content personne_physique :
              personne_physique.résidence_principale
            -- Entreprise : false
          )
        consequence fulfilled
      ///
      /// 3° L'immeuble à usage d'habitation est situé dans une commune mentionnée à
      /// l'annexe du présent décret ;
      ///

      scope CalculAide:
        rule éligibilité_personne_physique state article_3_I_3
        under condition
          éligibilité_personne_physique
          and (
            match demandeur with pattern
            -- PersonnePhysique content personne_physique :
              Eligibilite_commune.éligibilité_commune of
                personne_physique.code_postal_commune
            -- Entreprise : false
          )
        consequence fulfilled
      ///
      /// 4° L'immeuble à usage d'habitation concerné, n'a jamais fait l'objet d'une aide
      /// financière à la réalisation de travaux de raccordement à un réseau en fibre
      /// optique ;
      ///

      scope CalculAide:
        rule éligibilité_personne_physique state article_3_I_4
        under condition
          éligibilité_personne_physique
          and (
            match demandeur with pattern
            -- PersonnePhysique content personne_physique :
              personne_physique.résidence_principale
            -- Entreprise : false
          )
        consequence fulfilled
      ///
      /// 5° Le quotient familial du demandeur pour l'année de référence ou l'année de sa
      /// dernière déclaration auprès de l'administration fiscale, obtenu en divisant son
      /// revenu fiscal de référence par le nombre de parts de son foyer fiscal, ne doit
      /// pas dépasser un seuil annuel défini par arrêté du ministre chargé des
      /// communications électroniques ;
      ///

      scope CalculAide:
        rule éligibilité_personne_physique state article_3_I_5
        under condition
          éligibilité_personne_physique
          and (
            match demandeur with pattern
            -- PersonnePhysique content personne_physique :
              personne_physique.quotient_familial
              <= seuil_quotient_familial_article_3_I_5
            -- Entreprise : false
          )
        consequence fulfilled
      ///
      /// 6° Un échec de raccordement au réseau en fibre optique a été constaté par ou
      /// pour le compte d'un opérateur de lignes de communications électroniques à très
      /// haut débit en fibre optique en raison de la nécessité de procéder à des travaux
      /// en partie privative.
      ///

      scope CalculAide:
        rule éligibilité_personne_physique state article_3_I_6
        under condition
          éligibilité_personne_physique
          and (
            match demandeur with pattern
            -- PersonnePhysique content personne_physique :
              personne_physique.échec_de_raccordement_constaté
            -- Entreprise : false
          )
        consequence fulfilled
      ///
      /// II. - Pour les entreprises :
      ///
      /// 1° Le montant de leur chiffre d'affaires annuel constaté lors de leur dernier
      /// exercice clos est inférieur à 2 millions d'euros ;
      ///

      scope CalculAide:
        rule éligibilité_entreprise state article_3_II_1
        under condition (
          match demandeur with pattern
          -- PersonnePhysique :
            false
          -- Entreprise content entreprise :
            entreprise.chiffre_affaire_dernier_exercice_clos <= $2,000,000.00
        )
        consequence fulfilled
      ///
      /// 2° Leur nombre de salariés est inférieur à 10 ;
      ///

      scope CalculAide:
        rule éligibilité_entreprise state article_3_II_2
        under condition
          éligibilité_entreprise
          and (
            match demandeur with pattern
            -- PersonnePhysique :
              false
            -- Entreprise content entreprise :
              entreprise.nombre_salariés <= 10
          )
        consequence fulfilled
      ///
      /// 3° Elles ont commencé à exercer leur activité depuis au moins un an à la date
      /// dépôt de la demande ;
      ///

      scope CalculAide:
        rule éligibilité_entreprise state article_3_II_3
        under condition
          éligibilité_entreprise
          and (
            match demandeur with pattern
            -- PersonnePhysique :
              false
            -- Entreprise content entreprise :
              entreprise.début_activité + 1 year <= date_demande
          )
        consequence fulfilled
      ///
      /// 4° Elles ne sont pas déclarées en situation de liquidation judiciaire au jour de
      /// la demande d'aide ;
      ///

      scope CalculAide:
        rule éligibilité_entreprise state article_3_II_4
        under condition
          éligibilité_entreprise
          and (
            match demandeur with pattern
            -- PersonnePhysique :
              false
            -- Entreprise content entreprise :
              not entreprise.en_liquidation_judiciaire_à_la_date_demande
          )
        consequence fulfilled
      ///
      /// 5° Le local faisant l'objet d'une demande d'aide est situé dans une commune
      /// mentionnée dans l'annexe au présent décret ;
      ///

      scope CalculAide:
        rule éligibilité_entreprise state article_3_II_5
        under condition
          éligibilité_entreprise
          and (
            match demandeur with pattern
            -- PersonnePhysique :
              false
            -- Entreprise content entreprise :
              Eligibilite_commune.éligibilité_commune of
                entreprise.code_postal_commune
          )
        consequence fulfilled
      ///
      /// 6° Le local n'a jamais fait l'objet d'une aide financière à la réalisation de
      /// travaux de raccordement à un réseau en fibre optique ;
      ///

      scope CalculAide:
        rule éligibilité_entreprise state article_3_II_6
        under condition
          éligibilité_entreprise
          and (
            match demandeur with pattern
            -- PersonnePhysique :
              false
            -- Entreprise content entreprise :
              entreprise.n_a_pas_déjà_bénéficié_de_l_aide
          )
        consequence fulfilled
      ///
      /// 7° Un échec de raccordement au réseau en fibre optique a été constaté par ou
      /// pour le compte d'un opérateur de lignes de communications électroniques à très
      /// haut débit en fibre optique en raison de la nécessité de procéder à des travaux
      /// en partie privative.
      ///

      scope CalculAide:
        rule éligibilité_entreprise state article_3_II_7
        under condition
          éligibilité_entreprise
          and (
            match demandeur with pattern
            -- PersonnePhysique :
              false
            -- Entreprise content entreprise :
              entreprise.échec_de_raccordement_constaté
          )
        consequence fulfilled
      ///
      /// III. - Un arrêté du ministre chargé des communications électroniques fixe les
      /// caractéristiques de l'attestation permettant d'attester pour les particuliers et
      /// pour les entreprises de l'impossibilité de procéder au raccordement.
      ///
      /// ## Article 4 | JORFARTI000051921607
      ///
      /// I. - Le montant de l'aide correspond à une somme forfaitaire, faisant référence
      /// à trois catégories de travaux :
      ///
      /// 1° Travaux de faible ampleur ;
      ///
      /// 2° Travaux d'ampleur moyenne ;
      ///
      /// 3° Gros travaux.
      ///
      /// La somme forfaitaire associée à chaque catégorie de travaux est définie par
      /// arrêté du ministre chargé de des communications électroniques.
      ///
      /// La notification d'attribution d'aide prend la forme d'une décision d'octroi
      /// notifiée au bénéficiaire, sur laquelle est inscrite la somme forfaitaire.
      ///
      /// L'aide est avancée au bénéficiaire, par la personne qu'il a désignée pour
      /// réaliser les travaux de raccordement.
      ///
      /// L'aide s'impute en totalité sur le montant, toutes taxes comprises, du montant
      /// de la facture, après toute remise, rabais, déduction ou avantage consenti par la
      /// personne désignée pour effectuer les travaux de raccordement.
      ///

      scope CalculAide:
        definition montant
          state plafond
        equals
          if montant > montant_facture_raccordement then montant_facture_raccordement else montant
      ///
      /// Après l'achèvement des travaux, la personne désignée pour les réaliser adresse
      /// une demande de remboursement de l'aide avancée.
      ///
      /// L'achèvement des travaux s'entend par la réalisation des travaux et prestations
      /// prévus dans le devis ainsi que des travaux et prestations nécessaires à
      /// l'utilisation des équipements, matériaux ou appareils installés conformément à
      /// leur destination.
      ///
      /// Le remboursement de l'aide est effectué en une seule fois sur le compte bancaire
      /// fourni par la personne ayant réalisé les travaux.
      ///
      /// II. - Un arrêté du ministre chargé de des communications électroniques fixe les
      /// modalités de détermination de la somme forfaitaire attribuée au demandeur et les
      /// caractéristiques minimales que toute personne désignée pour réaliser les travaux
      /// de raccordement doit remplir.
      ///
      /// ## Article 5 | JORFARTI000051921608
      ///
      /// L'Agence de services et de paiement assure la gestion et l'attribution de l'aide
      /// prévue à l'article 1er du présent décret.
      ///
      /// I. - Les personnes physiques et les entreprises adressent une demande à l'Agence
      /// de services et de paiement avant le 31 janvier 2027. Un arrêté du ministre
      /// chargé des communications électroniques peut avancer ou proroger la date de
      /// dépôt de la demande. L'Agence de services et de paiement assure l'instruction de
      /// la demande d'aide, détermine son montant et notifie au bénéficiaire une décision
      /// d'octroi.
      ///
      /// II. - L'Agence de services et de paiement assure également l'instruction de la
      /// demande de remboursement présentée par la personne désignée pour réaliser les
      /// travaux de raccordement.
      ///
      /// Cette demande est adressée à l'Agence de services et de paiement au plus tard le
      /// 30 juin 2027.
      ///
      /// L'Agence de services et de paiement assure l'instruction des demandes de
      /// remboursement de la somme inscrite sur la notification d'attribution d'aide et
      /// procède à son versement. Elle veille notamment à ce que les travaux nécessaires
      /// au raccordement à un réseau de communications électroniques en fibre optique
      /// aient été achevés à la date de dépôt de la demande de remboursement et que la
      /// personne désignée pour les réaliser réponde aux caractéristiques minimales.
      ///
      /// III. - Le ministre chargé des communications électroniques conclut une
      /// convention avec l'Agence de services et de paiement. Elle précise notamment le
      /// rôle de l'Agence de services et de paiement et les conditions dans lesquelles
      /// les frais exposés par l'Agence de services et de paiement au titre de cette
      /// gestion sont compensés par l'Etat.
      ///
      /// ## Article 6 | JORFARTI000051921609
      ///
      /// Des contrôles sur pièces sont réalisés par l'Agence de services et de paiement.
      ///
      /// Ces contrôles sont suivis, s'il y a lieu, du recouvrement, par l'Agence de
      /// services et de paiement, des aides indûment versées, en application du I de
      /// l'article L. 313-1 du code rural et de la pêche maritime.
      ///
      /// ## Article 7 | JORFARTI000051921611
      ///
      /// La présentation et l'instruction des demandes, notamment la liste et le contenu
      /// des pièces à fournir par les demandeurs, ainsi que les modalités de versement de
      /// l'aide sont précisées par arrêté du ministre chargé des communications
      /// électroniques.
      ///
      /// ## Article 8 | JORFARTI000051921612
      ///
      /// Le ministre de l'économie, des finances et de la souveraineté industrielle et
      /// numérique et le ministre auprès du ministre de l'économie, des finances et de la
      /// souveraineté industrielle et numérique, chargé de l'industrie et de l'énergie,
      /// sont chargés, chacun en ce qui le concerne, de l'exécution du présent décret,
      /// qui sera publié au Journal officiel de la République française.
      ///
      /// # Arrêté du 2 septembre 2025 relatif à l'aide à la réalisation des travaux en domaine privé pour le raccordement à un réseau en fibre optique
      ///
      /// ## Article 1 | JORFARTI000052281300
      ///
      /// I. - Le dossier de demande d'aide instituée par le décret susvisé est transmis
      /// par les personnes physiques ou morales à l'Agence de services et de paiement
      /// exclusivement par l'intermédiaire d'un téléservice disponible sur son site
      /// internet. A l'appui de leur demande, les personnes physiques ou morales
      /// concernées fournissent :
      ///
      /// II. - Pour les personnes physiques :
      ///
      /// 1° Une copie de la carte nationale d'identité, du passeport en cours de validité
      /// ou de l'un des documents de séjour mentionné à l'article L. 411-1 du code de
      /// l'entrée et du séjour des étrangers et du droit d'asile en cours de validité, à
      /// l'exception de ceux prévus aux 1° et 8° de ce même article, ou un justificatif
      /// numérique d'identité ;
      ///
      /// 2° L'adresse de la résidence principale correspondant à celle où seront réalisés
      /// les travaux pour le raccordement à la fibre ;
      ///
      /// 3° L'attestation d'échec de raccordement mentionnée à l'alinéa 3 du décret
      /// susvisé comportant les mentions prévues à l'article 4 ;
      ///
      /// 4° Le numéro fiscal du demandeur ;
      ///
      /// 5° Un justificatif de domicile peut également être demandé par l'Agence de
      /// services et de paiement si le traitement du dossier révèle une non-concordance
      /// entre l'adresse fiscale et l'adresse de la résidence principale de l'usager.
      ///
      /// III. - Pour les entreprises :
      ///
      /// 1° Le numéro du système d'identification du répertoire des établissements et sa
      /// dénomination sociale ;
      ///
      /// 2° L'adresse du local de l'entreprise correspondant à celle où seront réalisés
      /// les travaux pour le raccordement à la fibre ;
      ///
      /// 3° L'attestation d'échec de raccordement mentionnée au quatrième alinéa de
      /// l'article 3 du décret susvisé comportant les mentions précisées à l'article 3 ;
      ///
      /// 4° Une déclaration sur l'honneur portant sur le nombre de salariés de
      /// l'entreprise ;
      ///
      /// 5° Un justificatif du représentant légal de l'entreprise ;
      ///
      /// 6° Une copie de la carte nationale d'identité, du passeport, en cours de
      /// validité ou de l'un des documents de séjour mentionné à l'article L. 411-1 du
      /// code de l'entrée et du séjour des étrangers et du droit d'asile en cours de
      /// validité, à l'exception de ceux prévus aux 1° et 8° de ce même article ou un
      /// justificatif numérique d'identité du représentant légal de l'entreprise.
      ///
      /// IV. - Lorsque le dossier est incomplet, l'Agence de services et de paiement
      /// informe le demandeur des pièces ou informations manquantes exigées par les II et
      /// III du présent article. Elle fixe un délai de trois mois pour la réception de
      /// ces pièces ou informations.
      ///
      /// ## Article 2 | JORFARTI000052281303
      ///
      /// Le seuil mentionné au 5° de l'article 2 du décret susvisé est fixé à la somme de
      /// 29 316 euros.
      ///

      scope CalculAide:
        definition seuil_quotient_familial_article_3_I_5 equals $29,316.00
      ///
      /// ## Article 3 | JORFARTI000052281304
      ///
      /// Pour les personnes physiques, l'attestation mentionnée à l'article 3 du décret
      /// susvisé comporte les mentions suivantes :
      ///
      /// 1° Les nom et prénom de la personne ;
      ///
      /// 2° Le numéro unique de l'attestation, selon une nomenclature établie par
      /// l'opérateur ;
      ///
      /// 3° L'adresse du logement, incluant le numéro, le type et le nom de la voie, le
      /// code postal et le nom de la commune ;
      ///
      /// 4° La nature du logement, qu'il s'agisse d'une maison individuelle ou d'un
      /// bâtiment d'habitation collectif ;
      ///
      /// 5° La typologie de travaux indiquée par l'intervenant de l'opérateur
      /// correspondant aux typologies indiquées à l'article 5 du présent arrêté ;
      ///
      /// 6° L'indication selon laquelle l'attestation constitue une pièce nécessaire à
      /// l'instruction de la demande par l'Agence de service et de paiement et doit être
      /// conservée par le demandeur ;
      ///
      /// 7° Le logo et la dénomination sociale de l'opérateur commercial.
      ///
      /// ## Article 4 | JORFARTI000052281305
      ///
      /// Pour les entreprises, l'attestation mentionnée à l'article 3 du décret susvisé
      /// comporte les mentions suivantes :
      ///
      /// 1° Sa dénomination sociale et son numéro d'inscription au système
      /// d'identification du répertoire des établissements ;
      ///
      /// 2° Le numéro unique de l'attestation, selon une nomenclature établie par
      /// l'opérateur ;
      ///
      /// 3° L'adresse du lieu d'exercice de l'activité économique, incluant le numéro, le
      /// type et le nom de la voie, le code postal et le nom de la commune ;
      ///
      /// 4° La typologie de travaux indiquée par l'intervenant de l'opérateur
      /// correspondant aux typologies indiquées à l'article 5 du présent arrêté ;
      ///
      /// 5° La nature du local professionnel où seront réalisés les travaux, qu'il
      /// s'agisse d'un bâtiment individuel ou collectif ;
      ///
      /// 6° L'indication selon laquelle l'attestation constitue une pièce nécessaire à
      /// l'instruction de sa demande par l'Agence de service et de paiement ;
      ///
      /// 7° Le logo et la dénomination sociale de l'opérateur commercial.
      ///
      /// ## Article 5 | JORFARTI000052281306
      ///
      /// Les travaux pouvant donner lieu à l'attribution de l'une des sommes forfaitaires
      /// mentionnées au premier alinéa de l'article 4 du décret susvisé sont classés en
      /// trois catégories en fonction de leur ampleur :
      ///
      /// 1° Les travaux de faible ambleur, pouvant donner lieu à l'attribution de la
      /// somme de 400 euros ;
      ///

      scope CalculAide:
        definition montant
          state forfait
        under condition ampleur_travaux with pattern FaibleAmpleur
        consequence equals
          $400.00
      ///
      /// 2° Les travaux d'ampleur moyenne, pouvant donner lieu à l'attribution de la
      /// somme de 800 euros ;
      ///

      scope CalculAide:
        definition montant
          state forfait
        under condition ampleur_travaux with pattern AmpleurMoyenne
        consequence equals
          $800.00
      ///
      /// 3° Les gros travaux, pouvant donner lieu à l'attribution de la somme de 1 200
      /// euros.

      scope CalculAide:
        definition montant
          state forfait
        under condition ampleur_travaux with pattern GrosTravaux
        consequence equals
          $1,200.00
      //
      // La description des travaux se rattachant à ces catégories est annexée au présent
      // arrêté.
      //
      // ## Article 6 | JORFARTI000052281307
      //
      // I. - Pour obtenir le remboursement de l'avance de l'aide, la personne désignée
      // pour réaliser les travaux pour le raccordement à la fibre transmet une demande à
      // l'Agence de services et de paiement au moyen d'un formulaire disponible sur son
      // site internet.
      //
      // II. - Le dossier de demande de remboursement comporte les pièces et informations
      // suivantes :
      //
      // 1° La raison sociale ou sa dénomination et son numéro d'inscription au système
      // d'identification du répertoire des établissements, ainsi que l'adresse de son
      // siège ;
      //
      // 2° La facture émise correspondante aux travaux pour le raccordement à la fibre.
      // La facture comporte, outre les mentions prévues à l'article 289 du code général
      // des impôts s'agissant de la facture, les informations suivantes :
      //
      // i) Le montant de l'aide attribuée à la personne physique ou l'entreprise pour
      // laquelle les travaux pour le raccordement à la fibre ont été réalisés ;
      //
      // ii) Le nom prénom ou dénomination sociale et l'adresse de la personne physique
      // ou l'entreprise pour laquelle les travaux pour le raccordement à la fibre ont
      // été réalisés ;
      //
      // iii) La date d'achèvement des travaux ;
      //
      // 3° Les coordonnées bancaires de la personne formulant la demande de paiement ;
      //
      // 4° Sa raison sociale ou sa dénomination et son numéro d'inscription au système
      // d'identification du répertoire des établissements ;
      //
      // 5° Un justificatif du représentant légal du demandeur attestant de sa qualité à
      // représenter l'entreprise ;
      //
      // 6° Une copie de la carte nationale d'identité, du passeport, en cours de
      // validité ou de l'un des documents de séjour mentionné à l'article L. 411-1 du
      // code de l'entrée et du séjour des étrangers et du droit d'asile en cours de
      // validité, à l'exception de ceux prévus aux 1° et 8° de ce même article ou un
      // justificatif numérique d'identité du représentant légal du demandeur ;
      //
      // 7° La notification d'attribution d'aide délivrée par l'Agence de services et de
      // paiement à la personne physique ou l'entreprise pour laquelle les travaux pour
      // le raccordement à la fibre ont été réalisés.
      //
      // III. - Lorsque le dossier est incomplet, l'Agence de services et de paiement
      // informe le demandeur des pièces ou informations manquantes exigées par le II du
      // présent article. Elle fixe un délai de trois mois pour la réception de ces
      // pièces ou informations.
      //
      // ## Article 7 | JORFARTI000052281310
      //
      // Le présent arrêté sera publié au Journal officiel de la République française.
    }
}

/// test_aide_fibre.catala_fr
pub mod program {
    use rustala::rustala;

    rustala! {
      > Using Aide_travaux_raccordement_fibre_optique as A
      // > Usage de Aide_travaux_raccordement_fibre_optique en tant que A
      ///

      /* #[test] */
      declaration scope Test1:
        output calcul content A.CalculAide

      scope Test1:
        definition calcul equals
          output of A.CalculAide with {
            -- demandeur:
              (
                A.Demandeur.PersonnePhysique content (
                  A.PersonnePhysique {
                    -- travaux_dans_maison_individuelle_par_occupant: true
                    -- résidence_principale: true
                    -- code_postal_commune: 97233
                    -- n_a_pas_déjà_bénéficié_de_l_aide: true
                    -- quotient_familial: $5,000.00
                    -- échec_de_raccordement_constaté: true
                  }
                )
              )
            -- montant_facture_raccordement: $10,000.00
            -- date_achèvement: |2026-01-01|
            -- date_demande: |2025-10-18|
            -- ampleur_travaux: A.AmpleurTravaux.GrosTravaux
          }

        assertion calcul.éligibilité
        assertion calcul.montant = $1,200.00
    }
}

#[test]
fn test1() {
    // Catala: assertion calcul.éligibilité (and the amount assertions of Test1)
    program::test1(&program::Test1In {}).unwrap();
}
