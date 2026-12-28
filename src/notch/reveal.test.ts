import { describe, expect, it } from "vitest";
import { RevealMachine, TOUCH_HOLD_MS, type Phase, type RevealConfig, type Timers } from "./reveal";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

// Relógio falso: os testes avançam o tempo à mão.
class FakeClock implements Timers {
  now = 0;
  private next = 1;
  private pending = new Map<number, { at: number; run: () => void }>();
  set(run: () => void, ms: number) {
    const id = this.next++;
    this.pending.set(id, { at: this.now + ms, run });
    return id;
  }
  clear(id: number) {
    this.pending.delete(id);
  }
  async advance(ms: number) {
    const end = this.now + ms;
    for (;;) {
      await Promise.resolve();
      await Promise.resolve();
      const due = [...this.pending.entries()]
        .filter(([, t]) => t.at <= end)
        .sort((a, b) => a[1].at - b[1].at)[0];
      if (!due) break;
      this.pending.delete(due[0]);
      this.now = due[1].at;
      due[1].run();
    }
    this.now = end;
    await Promise.resolve();
    await Promise.resolve();
  }
}

const CONFIG: RevealConfig = { revealDelayMs: 150, hideDelayMs: 600, effectMs: 180 };

function setup(config: RevealConfig = CONFIG) {
  const clock = new FakeClock();
  const phases: Phase[] = [];
  const regions: boolean[] = [];
  const machine = new RevealMachine(
    config,
    clock,
    (p) => phases.push(p),
    (r) => {
      regions.push(r);
      return Promise.resolve();
    },
  );
  return { clock, phases, regions, machine };
}

async function revealed(config?: RevealConfig) {
  const t = setup(config);
  t.machine.stripMove();
  await t.clock.advance(150 + (config ?? CONFIG).effectMs);
  return t;
}

describe("máquina de aparecer e sumir (research.md R4)", () => {
  it("aparece depois de 150 ms parado sobre o traço, abrindo a região antes do efeito", async () => {
    const { clock, machine, phases, regions } = setup();
    machine.stripMove();
    await clock.advance(149);
    expect(machine.phase).toBe("arming");
    expect(regions).toEqual([]);
    await clock.advance(1);
    expect(regions).toEqual([true]);
    expect(machine.phase).toBe("showing");
    await clock.advance(180);
    expect(machine.phase).toBe("shown");
    expect(phases).toEqual(["arming", "showing", "shown"]);
  });

  it("mover-se dentro do traço recomeça a espera (deslizar pela borda não arma)", async () => {
    const { clock, machine, regions } = setup();
    for (let i = 0; i < 10; i++) {
      machine.stripMove();
      await clock.advance(100);
    }
    expect(regions).toEqual([]);
    expect(machine.phase).toBe("arming");
  });

  it("passagem rápida não aparece", async () => {
    const { clock, machine, regions } = setup();
    machine.stripMove();
    await clock.advance(60);
    machine.stripLeave();
    await clock.advance(1000);
    expect(machine.phase).toBe("hidden");
    expect(regions).toEqual([]);
  });

  it("some 600 ms depois de sair, e só fecha a região depois do efeito", async () => {
    const { clock, machine, regions } = await revealed();
    machine.leave();
    await clock.advance(599);
    expect(machine.phase).toBe("leaving");
    await clock.advance(1);
    expect(machine.phase).toBe("hiding");
    expect(regions).toEqual([true]);
    await clock.advance(180);
    expect(machine.phase).toBe("hidden");
    expect(regions).toEqual([true, false]);
  });

  it("voltar durante a espera cancela; voltar durante o efeito reverte", async () => {
    const { clock, machine, regions } = await revealed();
    machine.leave();
    await clock.advance(300);
    machine.enter();
    expect(machine.phase).toBe("shown");
    await clock.advance(2000);
    expect(machine.phase).toBe("shown");

    machine.leave();
    await clock.advance(600 + 90);
    expect(machine.phase).toBe("hiding");
    machine.enter();
    expect(machine.phase).toBe("showing");
    await clock.advance(180);
    expect(machine.phase).toBe("shown");
    expect(regions).toEqual([true]);
  });

  it("card aberto segura o notch à mostra", async () => {
    const { clock, machine } = await revealed();
    machine.setHold(true);
    machine.leave();
    await clock.advance(5000);
    expect(machine.phase).toBe("shown");
    machine.setHold(false);
    await clock.advance(600 + 180);
    expect(machine.phase).toBe("hidden");
  });

  it("abrir o card durante a saída devolve o notch", async () => {
    const { clock, machine } = await revealed();
    machine.leave();
    await clock.advance(650);
    machine.setHold(true);
    await clock.advance(5000);
    expect(machine.phase).toBe("shown");
  });

  it("toque mostra na hora e some 3 s depois do último toque", async () => {
    const { clock, machine, regions } = setup();
    machine.stripTouch();
    await clock.advance(0);
    expect(regions).toEqual([true]);
    await clock.advance(180);
    expect(machine.phase).toBe("shown");
    await clock.advance(TOUCH_HOLD_MS - 500);
    machine.touchActivity();
    await clock.advance(TOUCH_HOLD_MS - 1);
    expect(machine.phase).toBe("shown");
    await clock.advance(1 + 180);
    expect(machine.phase).toBe("hidden");
    expect(regions).toEqual([true, false]);
  });

  it("com duração 0 chega ao fim sem depender do CSS", async () => {
    const config = { ...CONFIG, effectMs: 0 };
    const { clock, machine, regions } = await revealed(config);
    expect(machine.phase).toBe("shown");
    machine.leave();
    await clock.advance(600);
    expect(machine.phase).toBe("hidden");
    expect(regions).toEqual([true, false]);
  });

  it("resposta de um pedido antigo não reabre o notch", async () => {
    const clock = new FakeClock();
    let resolve: () => void = () => undefined;
    const regions: boolean[] = [];
    const machine = new RevealMachine(CONFIG, clock, () => undefined, (r) => {
      regions.push(r);
      return r ? new Promise<void>((done) => (resolve = done)) : Promise.resolve();
    });
    machine.stripMove();
    await clock.advance(150);
    machine.stripLeave();
    resolve();
    await clock.advance(1000);
    expect(machine.phase).toBe("hidden");
    // A região que abriu é fechada de novo.
    expect(regions).toEqual([true, false]);
  });

  it("não usa setInterval nem lê o cursor (FR-007)", () => {
    const source = readFileSync(resolve(process.cwd(), "src/notch/reveal.ts"), "utf8");
    expect(source).not.toMatch(/setInterval/);
    expect(source).not.toMatch(/requestAnimationFrame/);
  });
});

describe("máquina: toque e tempos do tema (revisão de QA)", () => {
  it("o pointerleave depois de um toque não desfaz nada", async () => {
    const { clock, machine, regions } = setup();
    machine.stripTouch();
    machine.stripLeave();
    await clock.advance(180);
    expect(machine.phase).toBe("shown");
    machine.leave();
    await clock.advance(TOUCH_HOLD_MS - 1);
    expect(machine.phase).toBe("shown");
    await clock.advance(1 + 180);
    expect(machine.phase).toBe("hidden");
    expect(regions).toEqual([true, false]);
  });

  it("toque durante o efeito e card aberto e fechado: termina escondido", async () => {
    const { clock, machine } = setup();
    machine.stripTouch();
    await clock.advance(50);
    expect(machine.phase).toBe("showing");
    machine.touchActivity();
    machine.setHold(true);
    await clock.advance(5000);
    expect(machine.phase).toBe("shown");
    machine.setHold(false);
    await clock.advance(TOUCH_HOLD_MS + 180);
    expect(machine.phase).toBe("hidden");
  });

  it("voltar ao mouse depois de um toque cancela o sumiço do toque", async () => {
    const { clock, machine } = setup();
    machine.stripTouch();
    await clock.advance(180);
    machine.enter();
    await clock.advance(TOUCH_HOLD_MS * 2);
    expect(machine.phase).toBe("shown");
    machine.leave();
    await clock.advance(600 + 180);
    expect(machine.phase).toBe("hidden");
  });

  it("usa os tempos recebidos, inclusive depois de configure()", async () => {
    const { clock, machine } = setup({ revealDelayMs: 400, hideDelayMs: 1000, effectMs: 0 });
    machine.stripMove();
    await clock.advance(399);
    expect(machine.phase).toBe("arming");
    await clock.advance(1);
    expect(machine.phase).toBe("shown");
    machine.configure({ revealDelayMs: 400, hideDelayMs: 200, effectMs: 0 });
    machine.leave();
    await clock.advance(200);
    expect(machine.phase).toBe("hidden");
  });

  it("reset volta ao traço e pede a região fechada", async () => {
    const { clock, machine, regions } = await revealed();
    machine.reset();
    await clock.advance(0);
    expect(machine.phase).toBe("hidden");
    expect(regions).toEqual([true, false]);
  });
});

describe("atalho de teclado (spec 004b, research.md R5)", () => {
  it("(a) escondido: aparece e fica visível sem o mouse", async () => {
    const t = setup();
    expect(t.machine.shortcutToggle()).toBe("show");
    await t.clock.advance(180);
    expect(t.machine.phase).toBe("shown");
    await t.clock.advance(10_000);
    expect(t.machine.phase).toBe("shown");
    expect(t.regions).toEqual([true]);
  });

  it("(a2) de novo: volta ao traço", async () => {
    const t = setup();
    t.machine.shortcutToggle();
    await t.clock.advance(180);
    expect(t.machine.shortcutToggle()).toBe("hide");
    expect(t.machine.phase).toBe("hiding");
    await t.clock.advance(180);
    expect(t.machine.phase).toBe("hidden");
    expect(t.regions).toEqual([true, false]);
  });

  it("(b) o mouse entra e sai: a regra normal de sumir volta", async () => {
    const t = setup();
    t.machine.shortcutToggle();
    await t.clock.advance(180);
    t.machine.enter();
    t.machine.leave();
    await t.clock.advance(600 + 180);
    expect(t.machine.phase).toBe("hidden");
  });

  it("(c) com o card aberto, o atalho esconde mesmo assim", async () => {
    const t = await revealed();
    t.machine.enter();
    t.machine.setHold(true);
    expect(t.machine.shortcutToggle()).toBe("hide");
    await t.clock.advance(180);
    expect(t.machine.phase).toBe("hidden");
  });

  it("(d) sumindo (leaving ou hiding) ou armando: o atalho mostra", async () => {
    for (const stop of [100, 600 + 90]) {
      const t = await revealed();
      t.machine.leave();
      await t.clock.advance(stop);
      expect(["leaving", "hiding"]).toContain(t.machine.phase);
      expect(t.machine.shortcutToggle()).toBe("show");
      await t.clock.advance(5_000);
      expect(t.machine.phase).toBe("shown");
    }
    const t = setup();
    t.machine.stripMove();
    expect(t.machine.phase).toBe("arming");
    expect(t.machine.shortcutToggle()).toBe("show");
    await t.clock.advance(180);
    expect(t.machine.phase).toBe("shown");
  });

  it("(e) mostrado pelo mouse: o atalho esconde", async () => {
    const t = await revealed();
    t.machine.enter();
    expect(t.machine.shortcutToggle()).toBe("hide");
    await t.clock.advance(180);
    expect(t.machine.phase).toBe("hidden");
  });

  it("(f) fechar o card não solta o atalho", async () => {
    const t = setup();
    t.machine.shortcutToggle();
    await t.clock.advance(180);
    t.machine.setHold(true);
    t.machine.setHold(false);
    await t.clock.advance(10_000);
    expect(t.machine.phase).toBe("shown");
  });
});
