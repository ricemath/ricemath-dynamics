package main

import (
	"errors"
	"fmt"

	dynamics "github.com/ricemath/ricemath-dynamics-rust/go"
)

var _ = errors.Is

func ex0() {
	import dynamics "github.com/ricemath/ricemath-dynamics-rust/go"
	```

	## Quick start

	Program 1 gets a result. A system has a natural frequency of 2 radians per second and 5 percent damping. It is pulled 1 metre and let go.

	```go
	package main

	import (
		"fmt"

		dynamics "github.com/ricemath/ricemath-dynamics-rust/go"
	)

	func main() {
		sys, err := dynamics.NewSdof(2.0, 0.05)
		if err != nil {
			panic(err)
		}
		state, err := dynamics.FreeResponse(sys, 1.0, 0.0, 0.1)
		if err != nil {
			panic(err)
		}
		fmt.Printf("u=%.6f v=%.6f a=%.6f\n", state[0], state[1], state[2])
	}
}

func ex2() {
	sys, err := dynamics.NewSdof(6.283185307179586, 0.05)
	if err != nil {
		panic(err)
	}
	fmt.Printf("omega=%.6f zeta=%.6f\n", sys.Omega, sys.Zeta)
}

func ex3() {
	sys, err := dynamics.SdofFromPeriod(0.5, 0.05)
	if err != nil {
		panic(err)
	}
	fmt.Printf("omega=%.6f zeta=%.6f\n", sys.Omega, sys.Zeta)
}

func ex4() {
	sys, err := dynamics.SdofFromMassStiffness(2.0, 800.0, 8.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("omega=%.6f zeta=%.6f\n", sys.Omega, sys.Zeta)
}

func ex5() {
	sys, _ := dynamics.NewSdof(2.0, 0.05)
	fmt.Printf("period=%.6f\n", sys.Period())
}

func ex6() {
	sys, _ := dynamics.NewSdof(2.0, 0.05)
	fmt.Printf("damped omega=%.6f\n", sys.DampedOmega())
}

func ex7() {
	sys, _ := dynamics.NewSdof(2.0, 0.05)
	r, _ := dynamics.FreeResponse(sys, 1.0, 0.0, 0.1)
	fmt.Printf("u=%.6f v=%.6f a=%.6f\n", r[0], r[1], r[2])
}

func ex8() {
	sys, _ := dynamics.NewSdof(2.0, 0.05)
	r, _ := dynamics.StepResponse(sys, 1.0)
	fmt.Printf("u=%.6f v=%.6f\n", r[0], r[1])
}

func ex9() {
	sys, _ := dynamics.NewSdof(2.0, 0.05)
	r, _ := dynamics.RectangularPulseResponse(sys, 1.0, 2.0)
	fmt.Printf("u=%.6f v=%.6f\n", r[0], r[1])
}

func ex10() {
	sys, _ := dynamics.NewSdof(2.0, 0.05)
	r, _ := dynamics.RampStepResponse(sys, 1.0, 2.0)
	fmt.Printf("u=%.6f v=%.6f\n", r[0], r[1])
}

func ex11() {
	r, _ := dynamics.HarmonicResponse(0.05, 1.0)
	fmt.Printf("rd=%.6f phase=%.6f rv=%.6f ra=%.6f tr=%.6f\n", r[0], r[1], r[2], r[3], r[4])
}

func ex12() {
	r, _ := dynamics.ResonancePeak(0.05)
	fmt.Printf("r_peak=%.6f rd_peak=%.6f\n", r[0], r[1])
}

func ex13() {
	sys, _ := dynamics.NewSdof(2.0, 0.05)
	p := []float64{0, 1, 0}
	out := make([][3]float64, len(p))
	_ = dynamics.PiecewiseExact(sys, 0.1, p, [2]float64{0, 0}, out)
	fmt.Printf("last: u=%.6f v=%.6f a=%.6f\n", out[2][0], out[2][1], out[2][2])
}

func ex14() {
	v, _ := dynamics.PiecewisePeak(sys, 0.1, []float64{0, 1, 0})
	fmt.Printf("peak=%.6f\n", v)
}

func ex15() {
	sys, _ := dynamics.NewSdof(2.0, 0.05)
	p := []float64{0, 1, 0}
	out := make([][3]float64, len(p))
	_ = dynamics.Newmark(sys, 0.5, 0.25, 0.1, p, [2]float64{0, 0}, out)
	fmt.Printf("last: u=%.6f v=%.6f a=%.6f\n", out[2][0], out[2][1], out[2][2])
}

func ex16() {
	sys, _ := dynamics.NewSdof(2.0, 0.05)
	p := []float64{0, 1, 0}
	out := make([][3]float64, len(p))
	_ = dynamics.CentralDifference(sys, 0.1, p, [2]float64{0, 0}, out)
	fmt.Printf("last: u=%.6f v=%.6f a=%.6f\n", out[2][0], out[2][1], out[2][2])
}

func ex17() {
	out := make([][3]float64, 1)
	_ = dynamics.ResponseSpectrum([]float64{0, 1, 0}, 0.1, 0.05, []float64{1}, out)
	fmt.Printf("SD=%.6f PSV=%.6f PSA=%.6f\n", out[0][0], out[0][1], out[0][2])
}

func ex18() {
	c, _ := dynamics.RayleighCoefficients(10.0, 30.0, 0.05, 0.05)
	fmt.Printf("a0=%.6f a1=%.6f\n", c[0], c[1])
}

func ex19() {
	v, _ := dynamics.RayleighRatio(0.5, 0.001, 10.0)
	fmt.Printf("zeta=%.6f\n", v)
}

func ex20() {
	v, _ := dynamics.ZetaFromDecay(1.0, 0.5, uint32(1))
	fmt.Printf("zeta=%.6f\n", v)
}

func ex21() {
	v, _ := dynamics.ZetaFromHalfPower(9.5, 10.5)
	fmt.Printf("zeta=%.6f\n", v)
}

func ex22() {
	fmt.Println(dynamics.ModesWorkLen(2))
}

func ex23() {
	k := []float64{2, -1, -1, 2}
	m := []float64{1, 0, 0, 1}
	omega2 := make([]float64, 2)
	phi := make([]float64, 4)
	work := make([]float64, dynamics.ModesWorkLen(2))
	_ = dynamics.Modes(k, m, 2, omega2, phi, work)
	fmt.Printf("omega2=%.6f %.6f\n", omega2[0], omega2[1])
}

func ex24() {
	r, _ := dynamics.Participation([]float64{1, 0, 0, 1}, 2, []float64{1, 0}, []float64{1, 1})
	fmt.Printf("gamma=%.6f effective mass=%.6f\n", r[0], r[1])
}

func ex25() {
	v, _ := dynamics.Srss([]float64{3, 4})
	fmt.Printf("srss=%.6f\n", v)
}

func ex26() {
	v, _ := dynamics.CqcCorrelation(0.9, 0.05)
	fmt.Printf("correlation=%.6f\n", v)
}

func ex27() {
	v, _ := dynamics.Cqc([]float64{3, 4}, []float64{10, 10.5}, 0.05)
	fmt.Printf("cqc=%.6f\n", v)
}

func main() {
	fmt.Println("--- 0")
	ex0()
	fmt.Println("--- 2")
	ex2()
	fmt.Println("--- 3")
	ex3()
	fmt.Println("--- 4")
	ex4()
	fmt.Println("--- 5")
	ex5()
	fmt.Println("--- 6")
	ex6()
	fmt.Println("--- 7")
	ex7()
	fmt.Println("--- 8")
	ex8()
	fmt.Println("--- 9")
	ex9()
	fmt.Println("--- 10")
	ex10()
	fmt.Println("--- 11")
	ex11()
	fmt.Println("--- 12")
	ex12()
	fmt.Println("--- 13")
	ex13()
	fmt.Println("--- 14")
	ex14()
	fmt.Println("--- 15")
	ex15()
	fmt.Println("--- 16")
	ex16()
	fmt.Println("--- 17")
	ex17()
	fmt.Println("--- 18")
	ex18()
	fmt.Println("--- 19")
	ex19()
	fmt.Println("--- 20")
	ex20()
	fmt.Println("--- 21")
	ex21()
	fmt.Println("--- 22")
	ex22()
	fmt.Println("--- 23")
	ex23()
	fmt.Println("--- 24")
	ex24()
	fmt.Println("--- 25")
	ex25()
	fmt.Println("--- 26")
	ex26()
	fmt.Println("--- 27")
	ex27()
}
