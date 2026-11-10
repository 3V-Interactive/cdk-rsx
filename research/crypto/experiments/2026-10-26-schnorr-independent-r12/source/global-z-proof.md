# Global-Z proof notes

**mapping**: phi_T(x,y)=(x*T^2,y*T^3), on y^2=x^3+7*T^6; Jacobian a=0 formulas remain valid

**preparation**: C=Z(2P), phi_C(2P)=(Xd,Yd). Start phi_C(P) at Z=1; mixed additions record H_i=Z_(i+1)/Z_i.

**nonzero**: P is a validated nonidentity point in the prime-order, cofactor-one secp256k1 group. No finite point has Y=0; C=2Y(P) is nonzero. Odd1..13P are never +/-2P because n>17; all seven H ratios and final scale are nonzero.

**align**: L=last isomorphic Z. Suffix product product_(j=i..6)H_j=L/Z_i rescales each row to omitted denominator L. T=C*L. Table XY=(x(oddP)*T^2,y(oddP)*T^3).

**endomorphism**: beta multiplication on X commutes with phi_T; both GLV components retain their full scalar values/signs.

**generator**: For finite accumulator, az=Zacc*T, U=Gx*az^2,S=Gy*az^3; mixed output Z=Zacc*H, not az*H. For identity, XY=Gx*T^2,Gy*T^3,Z=1.

**comparison**: Correct only the final denominator: Zoriginal=Zacc*T; compare X=Rx*Zoriginal^2 and Y=Ry*Zoriginal^3, rejecting identity and opposite Y.

**bounds**: Copied local public formulas keep X<=6,Y<=3,Z<=2. Mixed U/S are magnitude1; H<=8,R<=5; final differences<=8/5. Ratio products use1*8, then square/cube magnitude1. Every table XY and beta image has magnitude1 after multiplication or weak normalization. Generator az and corrected final Z are multiplication outputs of magnitude1. All product/square operands<=8; no changed GFp backend or bound.
