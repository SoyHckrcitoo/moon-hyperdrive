package es.soyhckrcitoo.hyperdrive;

/** Original blocky hypercars. Names descriptive only; no manufacturer models/logos. */
public enum CarType {
    LYKAN("lykan_hypersport", 1.55, 140.0, 0x7B2FF7),
    CHIRON("chiron", 1.45, 160.0, 0x1E90FF),
    REVUELTO("revuelto", 1.50, 130.0, 0xFF8C00),
    JESKO("jesko", 1.60, 120.0, 0xE8E8E8),
    NEVERA("nevera", 1.35, 110.0, 0x00C2A8);

    public final String id;
    /** Top speed multiplier (blocks/tick scale). */
    public final double speed;
    public final double health;
    public final int defaultPaint;
    CarType(String id, double speed, double health, int paint) {
        this.id = id; this.speed = speed; this.health = health; this.defaultPaint = paint;
    }
    public static CarType byId(String id) {
        for (CarType t : values()) if (t.id.equals(id)) return t;
        return LYKAN;
    }
}
