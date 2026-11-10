// Generated test-only source population for actual stored-field migration.
fn populate_source(db:&cdk_rsx_ashroot::Database<schema::v1::Spec>,scope:&Scope<'_>)->cdk_rsx_ashroot::Result<Vec<api::Row>>{
use crate::rows::{self,Model};let mut expected=Vec::new();
#[cfg(any(feature="tables1",feature="tables10",feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row000::make(api::Input{seed:0*1000+key,score:key*23+0,parent:if config::RELATIONS && 0%4!=0{Some(key)}else{None}})?;
row.country=97;
row.amount=98765+u128::from(key);row.state=6;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table000>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table000>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables10",feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row001::make(api::Input{seed:1*1000+key,score:key*23+1,parent:if config::RELATIONS && 1%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table001>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table001>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables10",feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row002::make(api::Input{seed:2*1000+key,score:key*23+2,parent:if config::RELATIONS && 2%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table002>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table002>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables10",feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row003::make(api::Input{seed:3*1000+key,score:key*23+3,parent:if config::RELATIONS && 3%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table003>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table003>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables10",feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row004::make(api::Input{seed:4*1000+key,score:key*23+4,parent:if config::RELATIONS && 4%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table004>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table004>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables10",feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row005::make(api::Input{seed:5*1000+key,score:key*23+5,parent:if config::RELATIONS && 5%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table005>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table005>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables10",feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row006::make(api::Input{seed:6*1000+key,score:key*23+6,parent:if config::RELATIONS && 6%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table006>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table006>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables10",feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row007::make(api::Input{seed:7*1000+key,score:key*23+7,parent:if config::RELATIONS && 7%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table007>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table007>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables10",feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row008::make(api::Input{seed:8*1000+key,score:key*23+8,parent:if config::RELATIONS && 8%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table008>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table008>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables10",feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row009::make(api::Input{seed:9*1000+key,score:key*23+9,parent:if config::RELATIONS && 9%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table009>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table009>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row010::make(api::Input{seed:10*1000+key,score:key*23+10,parent:if config::RELATIONS && 10%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table010>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table010>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row011::make(api::Input{seed:11*1000+key,score:key*23+11,parent:if config::RELATIONS && 11%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table011>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table011>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row012::make(api::Input{seed:12*1000+key,score:key*23+12,parent:if config::RELATIONS && 12%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table012>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table012>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row013::make(api::Input{seed:13*1000+key,score:key*23+13,parent:if config::RELATIONS && 13%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table013>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table013>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row014::make(api::Input{seed:14*1000+key,score:key*23+14,parent:if config::RELATIONS && 14%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table014>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table014>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row015::make(api::Input{seed:15*1000+key,score:key*23+15,parent:if config::RELATIONS && 15%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table015>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table015>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row016::make(api::Input{seed:16*1000+key,score:key*23+16,parent:if config::RELATIONS && 16%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table016>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table016>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row017::make(api::Input{seed:17*1000+key,score:key*23+17,parent:if config::RELATIONS && 17%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table017>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table017>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row018::make(api::Input{seed:18*1000+key,score:key*23+18,parent:if config::RELATIONS && 18%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table018>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table018>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row019::make(api::Input{seed:19*1000+key,score:key*23+19,parent:if config::RELATIONS && 19%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table019>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table019>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row020::make(api::Input{seed:20*1000+key,score:key*23+20,parent:if config::RELATIONS && 20%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table020>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table020>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row021::make(api::Input{seed:21*1000+key,score:key*23+21,parent:if config::RELATIONS && 21%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table021>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table021>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row022::make(api::Input{seed:22*1000+key,score:key*23+22,parent:if config::RELATIONS && 22%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table022>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table022>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row023::make(api::Input{seed:23*1000+key,score:key*23+23,parent:if config::RELATIONS && 23%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table023>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table023>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables25",feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row024::make(api::Input{seed:24*1000+key,score:key*23+24,parent:if config::RELATIONS && 24%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table024>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table024>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row025::make(api::Input{seed:25*1000+key,score:key*23+25,parent:if config::RELATIONS && 25%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table025>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table025>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row026::make(api::Input{seed:26*1000+key,score:key*23+26,parent:if config::RELATIONS && 26%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table026>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table026>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row027::make(api::Input{seed:27*1000+key,score:key*23+27,parent:if config::RELATIONS && 27%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table027>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table027>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row028::make(api::Input{seed:28*1000+key,score:key*23+28,parent:if config::RELATIONS && 28%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table028>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table028>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row029::make(api::Input{seed:29*1000+key,score:key*23+29,parent:if config::RELATIONS && 29%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table029>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table029>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row030::make(api::Input{seed:30*1000+key,score:key*23+30,parent:if config::RELATIONS && 30%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table030>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table030>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row031::make(api::Input{seed:31*1000+key,score:key*23+31,parent:if config::RELATIONS && 31%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table031>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table031>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row032::make(api::Input{seed:32*1000+key,score:key*23+32,parent:if config::RELATIONS && 32%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table032>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table032>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row033::make(api::Input{seed:33*1000+key,score:key*23+33,parent:if config::RELATIONS && 33%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table033>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table033>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row034::make(api::Input{seed:34*1000+key,score:key*23+34,parent:if config::RELATIONS && 34%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table034>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table034>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row035::make(api::Input{seed:35*1000+key,score:key*23+35,parent:if config::RELATIONS && 35%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table035>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table035>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row036::make(api::Input{seed:36*1000+key,score:key*23+36,parent:if config::RELATIONS && 36%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table036>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table036>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row037::make(api::Input{seed:37*1000+key,score:key*23+37,parent:if config::RELATIONS && 37%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table037>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table037>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row038::make(api::Input{seed:38*1000+key,score:key*23+38,parent:if config::RELATIONS && 38%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table038>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table038>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row039::make(api::Input{seed:39*1000+key,score:key*23+39,parent:if config::RELATIONS && 39%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table039>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table039>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row040::make(api::Input{seed:40*1000+key,score:key*23+40,parent:if config::RELATIONS && 40%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table040>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table040>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row041::make(api::Input{seed:41*1000+key,score:key*23+41,parent:if config::RELATIONS && 41%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table041>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table041>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row042::make(api::Input{seed:42*1000+key,score:key*23+42,parent:if config::RELATIONS && 42%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table042>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table042>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row043::make(api::Input{seed:43*1000+key,score:key*23+43,parent:if config::RELATIONS && 43%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table043>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table043>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row044::make(api::Input{seed:44*1000+key,score:key*23+44,parent:if config::RELATIONS && 44%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table044>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table044>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row045::make(api::Input{seed:45*1000+key,score:key*23+45,parent:if config::RELATIONS && 45%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table045>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table045>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row046::make(api::Input{seed:46*1000+key,score:key*23+46,parent:if config::RELATIONS && 46%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table046>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table046>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row047::make(api::Input{seed:47*1000+key,score:key*23+47,parent:if config::RELATIONS && 47%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table047>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table047>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row048::make(api::Input{seed:48*1000+key,score:key*23+48,parent:if config::RELATIONS && 48%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table048>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table048>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables50",feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row049::make(api::Input{seed:49*1000+key,score:key*23+49,parent:if config::RELATIONS && 49%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table049>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table049>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row050::make(api::Input{seed:50*1000+key,score:key*23+50,parent:if config::RELATIONS && 50%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table050>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table050>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row051::make(api::Input{seed:51*1000+key,score:key*23+51,parent:if config::RELATIONS && 51%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table051>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table051>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row052::make(api::Input{seed:52*1000+key,score:key*23+52,parent:if config::RELATIONS && 52%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table052>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table052>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row053::make(api::Input{seed:53*1000+key,score:key*23+53,parent:if config::RELATIONS && 53%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table053>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table053>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row054::make(api::Input{seed:54*1000+key,score:key*23+54,parent:if config::RELATIONS && 54%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table054>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table054>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row055::make(api::Input{seed:55*1000+key,score:key*23+55,parent:if config::RELATIONS && 55%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table055>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table055>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row056::make(api::Input{seed:56*1000+key,score:key*23+56,parent:if config::RELATIONS && 56%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table056>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table056>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row057::make(api::Input{seed:57*1000+key,score:key*23+57,parent:if config::RELATIONS && 57%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table057>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table057>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row058::make(api::Input{seed:58*1000+key,score:key*23+58,parent:if config::RELATIONS && 58%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table058>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table058>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row059::make(api::Input{seed:59*1000+key,score:key*23+59,parent:if config::RELATIONS && 59%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table059>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table059>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row060::make(api::Input{seed:60*1000+key,score:key*23+60,parent:if config::RELATIONS && 60%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table060>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table060>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row061::make(api::Input{seed:61*1000+key,score:key*23+61,parent:if config::RELATIONS && 61%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table061>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table061>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row062::make(api::Input{seed:62*1000+key,score:key*23+62,parent:if config::RELATIONS && 62%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table062>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table062>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row063::make(api::Input{seed:63*1000+key,score:key*23+63,parent:if config::RELATIONS && 63%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table063>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table063>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row064::make(api::Input{seed:64*1000+key,score:key*23+64,parent:if config::RELATIONS && 64%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table064>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table064>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row065::make(api::Input{seed:65*1000+key,score:key*23+65,parent:if config::RELATIONS && 65%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table065>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table065>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row066::make(api::Input{seed:66*1000+key,score:key*23+66,parent:if config::RELATIONS && 66%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table066>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table066>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row067::make(api::Input{seed:67*1000+key,score:key*23+67,parent:if config::RELATIONS && 67%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table067>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table067>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row068::make(api::Input{seed:68*1000+key,score:key*23+68,parent:if config::RELATIONS && 68%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table068>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table068>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row069::make(api::Input{seed:69*1000+key,score:key*23+69,parent:if config::RELATIONS && 69%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table069>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table069>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row070::make(api::Input{seed:70*1000+key,score:key*23+70,parent:if config::RELATIONS && 70%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table070>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table070>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row071::make(api::Input{seed:71*1000+key,score:key*23+71,parent:if config::RELATIONS && 71%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table071>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table071>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row072::make(api::Input{seed:72*1000+key,score:key*23+72,parent:if config::RELATIONS && 72%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table072>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table072>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row073::make(api::Input{seed:73*1000+key,score:key*23+73,parent:if config::RELATIONS && 73%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table073>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table073>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row074::make(api::Input{seed:74*1000+key,score:key*23+74,parent:if config::RELATIONS && 74%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table074>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table074>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row075::make(api::Input{seed:75*1000+key,score:key*23+75,parent:if config::RELATIONS && 75%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table075>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table075>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row076::make(api::Input{seed:76*1000+key,score:key*23+76,parent:if config::RELATIONS && 76%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table076>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table076>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row077::make(api::Input{seed:77*1000+key,score:key*23+77,parent:if config::RELATIONS && 77%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table077>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table077>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row078::make(api::Input{seed:78*1000+key,score:key*23+78,parent:if config::RELATIONS && 78%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table078>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table078>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row079::make(api::Input{seed:79*1000+key,score:key*23+79,parent:if config::RELATIONS && 79%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table079>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table079>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row080::make(api::Input{seed:80*1000+key,score:key*23+80,parent:if config::RELATIONS && 80%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table080>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table080>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row081::make(api::Input{seed:81*1000+key,score:key*23+81,parent:if config::RELATIONS && 81%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table081>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table081>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row082::make(api::Input{seed:82*1000+key,score:key*23+82,parent:if config::RELATIONS && 82%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table082>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table082>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row083::make(api::Input{seed:83*1000+key,score:key*23+83,parent:if config::RELATIONS && 83%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table083>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table083>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row084::make(api::Input{seed:84*1000+key,score:key*23+84,parent:if config::RELATIONS && 84%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table084>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table084>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row085::make(api::Input{seed:85*1000+key,score:key*23+85,parent:if config::RELATIONS && 85%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table085>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table085>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row086::make(api::Input{seed:86*1000+key,score:key*23+86,parent:if config::RELATIONS && 86%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table086>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table086>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row087::make(api::Input{seed:87*1000+key,score:key*23+87,parent:if config::RELATIONS && 87%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table087>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table087>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row088::make(api::Input{seed:88*1000+key,score:key*23+88,parent:if config::RELATIONS && 88%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table088>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table088>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row089::make(api::Input{seed:89*1000+key,score:key*23+89,parent:if config::RELATIONS && 89%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table089>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table089>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row090::make(api::Input{seed:90*1000+key,score:key*23+90,parent:if config::RELATIONS && 90%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table090>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table090>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row091::make(api::Input{seed:91*1000+key,score:key*23+91,parent:if config::RELATIONS && 91%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table091>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table091>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row092::make(api::Input{seed:92*1000+key,score:key*23+92,parent:if config::RELATIONS && 92%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table092>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table092>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row093::make(api::Input{seed:93*1000+key,score:key*23+93,parent:if config::RELATIONS && 93%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table093>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table093>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row094::make(api::Input{seed:94*1000+key,score:key*23+94,parent:if config::RELATIONS && 94%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table094>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table094>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row095::make(api::Input{seed:95*1000+key,score:key*23+95,parent:if config::RELATIONS && 95%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table095>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table095>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row096::make(api::Input{seed:96*1000+key,score:key*23+96,parent:if config::RELATIONS && 96%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table096>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table096>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row097::make(api::Input{seed:97*1000+key,score:key*23+97,parent:if config::RELATIONS && 97%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table097>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table097>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row098::make(api::Input{seed:98*1000+key,score:key*23+98,parent:if config::RELATIONS && 98%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table098>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table098>(scope,key,row)?;
expected.push(row.summary(key));
}}
#[cfg(any(feature="tables100"))]
{for key in 1u64..=100{
let mut row=rows::Row099::make(api::Input{seed:99*1000+key,score:key*23+99,parent:if config::RELATIONS && 99%4!=0{Some(key)}else{None}})?;
row.country=97;
#[cfg(feature="hylix")] cdk_rsx_collections::hylix::ownership::scope(|owners|db.insert::<schema::v1::Table099>(scope,key,rows::owned(row,owners)))?;
#[cfg(not(feature="hylix"))] db.insert::<schema::v1::Table099>(scope,key,row)?;
expected.push(row.summary(key));
}}
Ok(expected)
}
