// Actual final source tail of insert_in. Search/unwind supply Some(Promotion);
// this local join does not claim that the arbitrary-height loop supplies it.
#[requires(valid(*layout) && storage.room()>0)]
#[requires(promotion!=None && promotion.unwrap_logic().entry@.len()==layout.key_bytes@+layout.value_bytes@)]
#[ensures(result==Ok(None) && (^self).len==len && (^storage).room()==storage.room()-1)]
#[ensures(nonnull((^self).root) && !storage.image().contains((^self).root))]
#[ensures(saved_shape(*layout,(^storage).image().get((^self).root).unwrap_logic(),1,false))]
#[ensures(forall<b:Int> 0<=b && b<layout.key_bytes@ ==> (^storage).image().get((^self).root).unwrap_logic()[8+b]==promotion.unwrap_logic().entry@[b])]
#[ensures(forall<b:Int> 0<=b && b<layout.value_bytes@ ==> (^storage).image().get((^self).root).unwrap_logic()[8+layout.key_bytes@+b]==promotion.unwrap_logic().entry@[layout.key_bytes@+b])]
#[ensures(forall<b:Int> 0<=b && b<16 ==> child_image(*layout,(^storage).image().get((^self).root).unwrap_logic(),1,0,b)==self.root@[b]
    && child_image(*layout,(^storage).image().get((^self).root).unwrap_logic(),1,1,b)==promotion.unwrap_logic().right@[b])]
#[ensures(forall<b:Block> b!=(^self).root ==> (^storage).image().get(b)==storage.image().get(b))]
