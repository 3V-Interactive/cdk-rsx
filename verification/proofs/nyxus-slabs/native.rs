pub fn native_run() {
    let data=[Fields {free:7,bump:11,live:3,reserved:[0x51;SLAB_RESERVED]},
        Fields {free:17,bump:19,live:5,reserved:[0x71;SLAB_RESERVED]},
        Fields {free:23,bump:29,live:7,reserved:[0x92;SLAB_RESERVED]},
        Fields {free:31,bump:37,live:11,reserved:[0xa5;SLAB_RESERVED]}];
    let mut headers=0;
    for class in 0..CLASSES {
        for populated in [false,true] {
            assert!(prepend::<2,1>(class,0,populated,data,Query {band:1,class:(class+1)%CLASSES,page_band:0,order:3,reserved:class%SLAB_RESERVED}));
            headers+=1;
            for domain in 0..3 {
                assert!(prepend::<3,2>(class,domain,populated,data,Query {band:(domain+1)%3,class:(class+1)%CLASSES,page_band:1,order:5,reserved:class%SLAB_RESERVED}));
                headers+=1;
            }
        }
        for kind in 0..4 {
            assert!(unlink::<2,1>(class,0,kind,data,Query {band:0,class:(class+1)%CLASSES,page_band:0,order:3,reserved:class%SLAB_RESERVED}));
            headers+=1;
            for domain in 0..3 {
                assert!(unlink::<3,2>(class,domain,kind,data,Query {band:domain,class:(class+1)%CLASSES,page_band:1,order:5,reserved:class%SLAB_RESERVED}));
                headers+=1;
            }
        }
    }
    let mut owners=0;
    for index in [0,17,27] {
        for query in [0,1,31,32,134,135,136,139,140,143,216,223] {
            for value in [0x51,0xa5] {
                assert!(owned_cycle::<2,1>(0,index,query,value));owners+=1;
                for domain in 0..3 {assert!(owned_cycle::<3,2>(domain,index,query,value));owners+=1;}
            }
        }
    }
    assert!(headers==1848 && owners==288);
    println!("NYXUS_SLABS_NATIVE_OK 1848 headers 288 owning joins");
}
