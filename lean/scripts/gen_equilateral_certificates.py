# Generates the exact ray identities (linear_combination certificates) and the
# arc case split of no_unit_equilateral_inside. Writes rays.lean and core.lean.
# Requires sympy. Output was pasted into BellmanForest/Basic.lean, then
# two_height_nonneg replaced the repeated nonnegativity proof.
import sympy as sp
c,s,r3,h,C,S=sp.symbols('cos10 sin10 r3 height C S')
half=sp.Rational(1,2)
# vertex offsets as functions of (C,S)=(cos phi, sin phi)
V=[(0,0),(C,S),(C*half - r3*half*S, r3*half*C + S*half)]
def ell(combo):
    j1,j2,j3=combo
    return sp.expand(-2*V[j1][1] + 2*h*V[j2][0] + V[j2][1] - 2*h*V[j3][0] + V[j3][1])
M={0:(1,0,None),6:(-half,r3*half,"2 * π / 3"),-6:(-half,-r3*half,"-(2 * π / 3)"),
   12:(-half,-r3*half,"4 * π / 3"),-12:(-half,r3*half,"-(4 * π / 3)")}
E={0:(1,0),1:(2*c**2-1,2*s*c),-1:(2*c**2-1,-2*s*c)}
def ray(k):
    m=round(k/6)*6; e=k-m
    cm,sm,mstr=M[m]; ce,se=E[e]
    cos=sp.expand(cm*ce-sm*se); sin=sp.expand(sm*ce+cm*se)
    if mstr is None:
        lean={0:"0",1:"π / 9",-1:"-(π / 9)"}[e]
    else:
        lean=mstr+{0:"",1:" + π / 9",-1:" - π / 9"}[e]
    return cos,sin,lean
T3=4*c**3-3*c
def cert(combo,k):
    cos,sin,_=ray(k)
    L=ell(combo).subs({C:cos,S:sin})
    T=sp.expand(s*L - s*2*h)
    U=sp.expand(T.coeff(h,1)); assert sp.expand(T - h*U - T.coeff(h,0))==0
    a1=sp.expand(U/(2*s)); assert sp.expand(a1*2*s-U)==0
    W=sp.expand(T - a1*(2*h*s-c)); assert not W.has(h)
    q,W0=sp.div(sp.Poly(W,r3),sp.Poly(r3-2*T3,r3))
    a2=sp.expand(-2*q.as_expr()); W0=sp.expand(W0.as_expr())
    if W0==0:
        q3,q4,rem=0,0,0
    else:
        (q3,q4),rem=sp.reduced(W0,[c**2+s**2-1,4*s**3-3*s+half],c,s,order='lex')
    assert sp.expand(rem)==0, (combo,k,rem)
    a3=sp.expand(q3); a4=sp.expand(-q4)
    chk=sp.expand(T-(a1*(2*h*s-c)+a2*(T3-r3/2)+a3*(c**2+s**2-1)+a4*(3*s-4*s**3-half)))
    assert chk==0
    return a1,a2,a3,a4
def simps_for(k):
    m=round(k/6)*6; e=k-m
    names=[]
    if m!=0 and e!=0:
        names+=["Real.cos_add","Real.sin_add"] if e>0 else ["Real.cos_sub","Real.sin_sub"]
    if m<0 or (m==0 and e<0):
        names+=["Real.cos_neg","Real.sin_neg"]
    if abs(m)==6: names+=["cos_two_thirds","sin_two_thirds"]
    if abs(m)==12: names+=["cos_four_thirds","sin_four_thirds"]
    if e!=0: names+=["cos_ninth","sin_ninth"]
    if k==0: names+=["Real.cos_zero","Real.sin_zero"]
    return ", ".join(names)
def lean(expr):
    return sp.sstr(expr).replace('**','^').replace('r3','√3')
sectors=[(-1,0,(1,1,0)),(0,1,(0,1,0)),(1,5,(0,1,2)),(5,6,(0,0,2)),(6,7,(2,0,2)),
         (7,11,(2,0,1)),(-11,-7,(2,0,1)),(-7,-6,(2,2,1)),(-6,-5,(1,2,1)),(-5,-1,(1,2,0))]
out=[]
for idx,(ka,kb,combo) in enumerate(sectors):
    L=ell(combo); A=sp.expand(L.coeff(C)); B=sp.expand(L.coeff(S))
    assert sp.expand(L-A*C-B*S)==0
    for side,k in (("a",ka),("b",kb)):
        a1,a2,a3,a4=cert(combo,k)
        _,_,ang=ray(k)
        out.append(f"""-- Machine-generated certificate (sympy); polynomial coefficients stay on one line.
set_option linter.style.longLine false in
/-- Sector {idx}, ray {k}·π/9. -/
theorem ray_{idx}_{side} :
    ({lean(A)}) * Real.cos ({ang}) +
      ({lean(B)}) * Real.sin ({ang}) = 2 * height := by
  apply mul_left_cancel₀ sin10_pos.ne'
  simp only [{simps_for(k)}]
  linear_combination ({lean(a1)}) * two_height_mul
    + ({lean(a2)}) * triple_cos
    + ({lean(a3)}) * pythagoras
    + ({lean(a4)}) * triple_sin
""")
    print(idx,ka,kb,combo,"A=",lean(A),"B=",lean(B))
open('rays.lean','w').write("\n".join(out))

SIMPS="Real.cos_add, Real.cos_sub, Real.sin_add, Real.sin_sub, Real.cos_neg, Real.sin_neg, Real.cos_zero, Real.sin_zero, cos_two_thirds, sin_two_thirds, cos_four_thirds, sin_four_thirds, cos_ninth, sin_ninth"
rays_text="\n".join(out).replace("ray_simps",SIMPS)
pre = r'''/-! ## No unit equilateral triangle fits strictly inside

Orientation `φ` of the triangle `p, p + u, p + u·sixth` (`u = e^{iφ}`): on each
of ten arcs, one positive combination of the nine "strictly inside"
inequalities (base for one vertex, each long side for one vertex) cancels `p`
and leaves `A cos φ + B sin φ < 2·height`. At both ends of the arc that form
equals `2·height` exactly, hence on the whole arc (`arc_lower_bound`):
contradiction. The exact values reduce to `cos 10°`, `sin 10°`, `√3`. -/

/-- cos 10°. -/
def cos10 : ℝ := Real.cos (π / 18)

/-- sin 10°. -/
def sin10 : ℝ := Real.sin (π / 18)

theorem sin10_pos : 0 < sin10 :=
  Real.sin_pos_of_pos_of_lt_pi (by positivity) (by linarith [Real.pi_pos])

theorem cos10_pos : 0 < cos10 :=
  Real.cos_pos_of_mem_Ioo ⟨by linarith [Real.pi_pos], by linarith [Real.pi_pos]⟩

theorem pythagoras : cos10 ^ 2 + sin10 ^ 2 = 1 := by
  unfold cos10 sin10
  rw [add_comm]
  exact Real.sin_sq_add_cos_sq _

theorem triple_cos : 4 * cos10 ^ 3 - 3 * cos10 = √3 / 2 := by
  unfold cos10
  rw [← Real.cos_three_mul, show 3 * (π / 18) = π / 6 by ring, Real.cos_pi_div_six]

theorem triple_sin : 3 * sin10 - 4 * sin10 ^ 3 = 1 / 2 := by
  unfold sin10
  rw [← Real.sin_three_mul, show 3 * (π / 18) = π / 6 by ring, Real.sin_pi_div_six]

/-- `height = cot 10° / 2`. -/
theorem two_height_mul : 2 * height * sin10 = cos10 := by
  have nonzero : Real.sin (π / 18) ≠ 0 := sin10_pos.ne'
  unfold height cos10 sin10
  rw [show 80 * π / 180 = π / 2 - π / 18 by ring, Real.tan_eq_sin_div_cos,
    Real.sin_pi_div_two_sub, Real.cos_pi_div_two_sub]
  field_simp

theorem height_pos : 0 < height := by
  have := two_height_mul
  have := sin10_pos
  have := cos10_pos
  nlinarith

theorem cos_ninth : Real.cos (π / 9) = 2 * cos10 ^ 2 - 1 := by
  unfold cos10
  rw [show π / 9 = 2 * (π / 18) by ring, Real.cos_two_mul]

theorem sin_ninth : Real.sin (π / 9) = 2 * sin10 * cos10 := by
  unfold cos10 sin10
  rw [show π / 9 = 2 * (π / 18) by ring, Real.sin_two_mul]

theorem cos_two_thirds : Real.cos (2 * π / 3) = -1 / 2 := by
  rw [show 2 * π / 3 = π - π / 3 by ring, Real.cos_pi_sub, Real.cos_pi_div_three]
  norm_num

theorem sin_two_thirds : Real.sin (2 * π / 3) = √3 / 2 := by
  rw [show 2 * π / 3 = π - π / 3 by ring, Real.sin_pi_sub, Real.sin_pi_div_three]

theorem cos_four_thirds : Real.cos (4 * π / 3) = -1 / 2 := by
  rw [show 4 * π / 3 = π / 3 + π by ring, Real.cos_add_pi, Real.cos_pi_div_three]
  norm_num

theorem sin_four_thirds : Real.sin (4 * π / 3) = -(√3 / 2) := by
  rw [show 4 * π / 3 = π / 3 + π by ring, Real.sin_add_pi, Real.sin_pi_div_three]

theorem sixth_re : sixth.re = 1 / 2 := by
  rw [sixth, Complex.exp_ofReal_mul_I_re, Real.cos_pi_div_three]

theorem sixth_im : sixth.im = √3 / 2 := by
  rw [sixth, Complex.exp_ofReal_mul_I_im, Real.sin_pi_div_three]

/-- A sinusoid at least `K ≥ 0` at both ends of an arc shorter than `π` is at
least `K` on the whole arc. -/
theorem arc_lower_bound {A B K θa θb φ : ℝ} (hK : 0 ≤ K) (ha : θa ≤ φ) (hb : φ ≤ θb)
    (hpos : 0 < θb - θa) (harc : θb - θa < π)
    (hKa : K ≤ A * Real.cos θa + B * Real.sin θa)
    (hKb : K ≤ A * Real.cos θb + B * Real.sin θb) :
    K ≤ A * Real.cos φ + B * Real.sin φ := by
  obtain ⟨x, hx, rfl⟩ : ∃ x, 0 ≤ x ∧ θb = φ + x := ⟨θb - φ, by linarith, by ring⟩
  obtain ⟨y, hy, rfl⟩ : ∃ y, 0 ≤ y ∧ θa = φ - y := ⟨φ - θa, by linarith, by ring⟩
  have hsx : 0 ≤ Real.sin x := Real.sin_nonneg_of_nonneg_of_le_pi hx (by linarith)
  have hsy : 0 ≤ Real.sin y := Real.sin_nonneg_of_nonneg_of_le_pi hy (by linarith)
  have hS : 0 < Real.sin (x + y) := Real.sin_pos_of_pos_of_lt_pi (by linarith) (by linarith)
  have hsum : Real.sin (x + y) ≤ Real.sin x + Real.sin y := by
    rw [Real.sin_add]
    nlinarith [Real.cos_le_one x, Real.cos_le_one y]
  have key : (A * Real.cos φ + B * Real.sin φ) * Real.sin (x + y) =
      (A * Real.cos (φ - y) + B * Real.sin (φ - y)) * Real.sin x +
        (A * Real.cos (φ + x) + B * Real.sin (φ + x)) * Real.sin y := by
    simp only [Real.cos_sub, Real.sin_sub, Real.cos_add, Real.sin_add]
    ring
  nlinarith [mul_le_mul_of_nonneg_right hKa hsx, mul_le_mul_of_nonneg_right hKb hsy,
    mul_le_mul_of_nonneg_left hsum hK]

/-- The three linear inequalities saying `z` is strictly inside. -/
theorem inside_facts {z : ℂ} (hz : z ∈ openForest) :
    0 < z.im ∧ 2 * height * z.re + z.im < height ∧ -(2 * height * z.re) + z.im < height := by
  obtain ⟨him, hside⟩ := hz
  have nonneg : 0 ≤ 2 * height := by linarith [height_pos]
  have up := mul_le_mul_of_nonneg_left (le_abs_self z.re) nonneg
  have down := mul_le_mul_of_nonneg_left (neg_le_abs z.re) nonneg
  exact ⟨him, by linarith, by linarith⟩

/-! ### Exact values at the arc ends -/

'''
# case split
def kexpr(k):
    return ray(k)[2]
cases=[(-11,-7,6,None,-7),(-7,-6,7,-7,-6),(-6,-5,8,-6,-5),(-5,-1,9,-5,-1),(-1,0,0,-1,0),
       (0,1,1,0,1),(1,5,2,1,5),(5,6,3,5,6),(6,7,4,6,7),(7,11,5,7,None)]
# lower/upper of phi region: None means -π / π
def thr(k): return f"({kexpr(k)})"
main=r'''/-- Core geometric fact, tight at exactly 80°: no unit equilateral triangle
fits strictly inside the forest. Numerically, base angles of 80.0000002° let
one fit. -/
theorem no_unit_equilateral_inside (p u : ℂ) (hu : ‖u‖ = 1) :
    p ∉ openForest ∨ p + u ∉ openForest ∨ p + u * sixth ∉ openForest := by
  by_contra hall
  simp only [not_or, not_not] at hall
  obtain ⟨hp, hq, hr⟩ := hall
  have hne : u ≠ 0 := by
    rintro rfl
    simp at hu
  have hre : u.re = Real.cos (Complex.arg u) := by rw [Complex.cos_arg hne, hu, div_one]
  have him : u.im = Real.sin (Complex.arg u) := by rw [Complex.sin_arg, hu, div_one]
  obtain ⟨p0, p1, p2⟩ := inside_facts hp
  obtain ⟨q0, q1, q2⟩ := inside_facts hq
  obtain ⟨r0, r1, r2⟩ := inside_facts hr
  simp only [Complex.add_re, Complex.add_im, Complex.mul_re, Complex.mul_im, sixth_re, sixth_im,
    hre, him] at q0 q1 q2 r0 r1 r2
  have lower := Complex.neg_pi_lt_arg u
  have upper := Complex.arg_le_pi u
  have pi_pos := Real.pi_pos
  generalize Complex.arg u = φ at *
'''
# nested case split over thresholds -7,-6,-5,-1,0,1,5,6,7
ths=[-7,-6,-5,-1,0,1,5,6,7]
combo_of={6:(2,0,1),7:(2,2,1),8:(1,2,1),9:(1,2,0),0:(1,1,0),1:(0,1,0),2:(0,1,2),3:(0,0,2),4:(2,0,2),5:(2,0,1)}
def case_body(sector_idx,ka,kb,indent):
    combo=combo_of[sector_idx]
    L=ell(combo); A=lean(sp.expand(L.coeff(C))); B=lean(sp.expand(L.coeff(S)))
    pad=" "*indent
    return (f"{pad}have bound := arc_lower_bound (φ := φ)\n"
            f"{pad}  (A := {A}) (B := {B})\n"
            f"{pad}  (θa := {kexpr(ka)}) (θb := {kexpr(kb)})\n"
            f"{pad}  (by linarith [height_pos]) (by linarith) (by linarith) (by linarith) (by linarith)\n"
            f"{pad}  ray_{sector_idx}_a.ge ray_{sector_idx}_b.ge\n"
            f"{pad}linarith [bound]\n")
regions=[(6,-11,-7),(7,-7,-6),(8,-6,-5),(9,-5,-1),(0,-1,0),(1,0,1),(2,1,5),(3,5,6),(4,6,7),(5,7,11)]
body=""
indent=2
for i,t in enumerate(ths):
    pad=" "*indent
    body+=(pad if i==0 else "")+f"rcases le_or_gt φ ({kexpr(t)}) with h{i} | h{i}\n"
    sidx,ka,kb=regions[i]
    body+=f"{pad}· "+case_body(sidx,ka,kb,indent+2).lstrip()
    if i==len(ths)-1:
        sidx,ka,kb=regions[-1]
        body+=f"{pad}· "+case_body(sidx,ka,kb,indent+2).lstrip()
    else:
        body+=f"{pad}· "
    indent+=2
open('core.lean','w').write(pre+rays_text+"\n"+main+body)
