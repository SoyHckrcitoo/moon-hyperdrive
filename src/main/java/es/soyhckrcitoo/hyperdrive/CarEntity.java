package es.soyhckrcitoo.hyperdrive;

import net.minecraft.entity.*;
import net.minecraft.entity.attribute.DefaultAttributeContainer;
import net.minecraft.entity.attribute.EntityAttributes;
import net.minecraft.entity.damage.DamageSource;
import net.minecraft.entity.data.DataTracker;
import net.minecraft.entity.data.TrackedData;
import net.minecraft.entity.data.TrackedDataHandlerRegistry;
import net.minecraft.entity.player.PlayerEntity;
import net.minecraft.item.ItemStack;
import net.minecraft.nbt.NbtCompound;
import net.minecraft.particle.ParticleTypes;
import net.minecraft.server.world.ServerWorld;
import net.minecraft.sound.SoundEvents;
import net.minecraft.text.Text;
import net.minecraft.util.ActionResult;
import net.minecraft.util.Arm;
import net.minecraft.util.Hand;
import net.minecraft.util.math.MathHelper;
import net.minecraft.util.math.Vec3d;
import net.minecraft.world.World;

public class CarEntity extends LivingEntity {
    private static final TrackedData<String> TYPE = DataTracker.registerData(CarEntity.class, TrackedDataHandlerRegistry.STRING);
    private static final TrackedData<Integer> PAINT = DataTracker.registerData(CarEntity.class, TrackedDataHandlerRegistry.INTEGER);
    private static final TrackedData<Integer> UPGRADE = DataTracker.registerData(CarEntity.class, TrackedDataHandlerRegistry.INTEGER);
    private static final TrackedData<Boolean> FLOODED = DataTracker.registerData(CarEntity.class, TrackedDataHandlerRegistry.BOOLEAN);

    public float wheelRotation;
    public float steering;
    private int waterTicks;

    public CarEntity(EntityType<? extends LivingEntity> type, World world) { super(type, world); this.setNoGravity(false); }
    public static DefaultAttributeContainer.Builder createAttributes() {
        return LivingEntity.createLivingAttributes()
            .add(EntityAttributes.GENERIC_MAX_HEALTH, 140.0)
            .add(EntityAttributes.GENERIC_MOVEMENT_SPEED, 0.4)
            .add(EntityAttributes.GENERIC_KNOCKBACK_RESISTANCE, 1.0);
    }
    @Override protected void initDataTracker() {
        super.initDataTracker();
        this.dataTracker.startTracking(TYPE, CarType.LYKAN.id);
        this.dataTracker.startTracking(PAINT, CarType.LYKAN.defaultPaint);
        this.dataTracker.startTracking(UPGRADE, 0);
        this.dataTracker.startTracking(FLOODED, false);
    }
    public CarType carType() { return CarType.byId(this.dataTracker.get(TYPE)); }
    public void setCarType(CarType t) {
        this.dataTracker.set(TYPE, t.id);
        this.dataTracker.set(PAINT, t.defaultPaint);
        this.getAttributeInstance(EntityAttributes.GENERIC_MAX_HEALTH).setBaseValue(t.health);
        this.setHealth((float) t.health);
    }
    public int paint() { return this.dataTracker.get(PAINT); }
    public void setPaint(int rgb) { this.dataTracker.set(PAINT, rgb); }
    public int upgrade() { return this.dataTracker.get(UPGRADE); }
    public void setUpgrade(int u) { this.dataTracker.set(UPGRADE, MathHelper.clamp(u, 0, 3)); }
    public boolean flooded() { return this.dataTracker.get(FLOODED); }
    /** 0 = perfect, 3 = wrecked. Drives smoke, tint and hood tilt. */
    public int damageStage() {
        float f = this.getHealth() / this.getMaxHealth();
        return f > 0.75f ? 0 : f > 0.5f ? 1 : f > 0.25f ? 2 : 3;
    }
    @Override public boolean isPushable() { return false; }
    @Override protected void pushAway(Entity entity) { }
    @Override public boolean collidesWith(Entity other) { return other.isCollidable(); }
    @Override public Iterable<ItemStack> getArmorItems() { return java.util.List.of(); }
    @Override public ItemStack getEquippedStack(EquipmentSlot slot) { return ItemStack.EMPTY; }
    @Override public void equipStack(EquipmentSlot slot, ItemStack stack) { }
    @Override public Arm getMainArm() { return Arm.RIGHT; }
    @Override public LivingEntity getControllingPassenger() {
        Entity p = this.getFirstPassenger();
        return p instanceof PlayerEntity player ? player : null;
    }
    @Override public double getMountedHeightOffset() { return 0.55; }
    @Override public ActionResult interact(PlayerEntity player, Hand hand) {
        if (this.getWorld().isClient) return ActionResult.SUCCESS;
        if (player.isSneaking()) {
            player.sendMessage(Text.translatable("msg.moonhyperdrive.stats",
                this.getHealth(), this.getMaxHealth(), this.upgrade(), this.flooded() ? "AHOGADO" : "OK"), true);
            return ActionResult.SUCCESS;
        }
        if (!this.hasPassengers()) { player.startRiding(this); return ActionResult.SUCCESS; }
        return ActionResult.PASS;
    }
    @Override public void travel(Vec3d movementInput) {
        LivingEntity driver = this.getControllingPassenger();
        if (driver instanceof PlayerEntity player && this.isAlive()) {
            this.setYaw(MathHelper.lerpAngleDegrees(0.35f, this.getYaw(), player.getYaw()));
            this.bodyYaw = this.getYaw(); this.headYaw = this.getYaw();
            float forward = player.forwardSpeed;
            this.steering = MathHelper.lerp(0.3f, this.steering, player.sidewaysSpeed);
            double top = 0.85 * this.carType().speed * (1.0 + 0.18 * this.upgrade());
            if (this.flooded() || this.damageStage() == 3 && this.getHealth() <= 2) top = 0.0;
            Vec3d vel = this.getVelocity();
            double rad = Math.toRadians(this.getYaw());
            Vec3d wish = new Vec3d(-Math.sin(rad) * forward * top, 0, Math.cos(rad) * forward * top);
            double accel = this.isOnGround() ? 0.18 : 0.03;
            vel = new Vec3d(MathHelper.lerp(accel, vel.x, wish.x), vel.y, MathHelper.lerp(accel, vel.z, wish.z));
            if (!this.isOnGround()) vel = vel.add(0, -0.08, 0);
            this.setVelocity(vel);
            this.move(MovementType.SELF, this.getVelocity());
            // Crash damage: hitting a wall at speed hurts the car, not just visually.
            if (this.horizontalCollision && this.getVelocity().horizontalLength() < 0.15
                    && Math.abs(forward) > 0.5 && top > 0.6 && !this.getWorld().isClient && this.age % 10 == 0) {
                this.damage(this.getDamageSources().generic(), 4.0f);
                this.playSound(SoundEvents.ENTITY_GENERIC_EXPLODE, 0.4f, 1.6f);
            }
            return;
        }
        Vec3d vel = this.getVelocity().multiply(0.8, 1.0, 0.8);
        if (!this.isOnGround()) vel = vel.add(0, -0.08, 0);
        this.setVelocity(vel);
        this.move(MovementType.SELF, this.getVelocity());
    }
    @Override public void tick() {
        super.tick();
        this.wheelRotation += (float) this.getVelocity().horizontalLength() * 2.2f;
        boolean inWater = this.isSubmergedInWater() || (this.isTouchingWater() && this.getVelocity().y < 0.1 && this.getY() < this.getWorld().getSeaLevel());
        if (!this.getWorld().isClient) {
            if (this.isTouchingWater()) {
                if (++this.waterTicks > 40 && !this.flooded()) {
                    this.dataTracker.set(FLOODED, true);
                    LivingEntity d = this.getControllingPassenger();
                    if (d instanceof PlayerEntity p) p.sendMessage(Text.translatable("msg.moonhyperdrive.flooded"), true);
                }
                if (this.flooded() && this.age % 20 == 0) this.damage(this.getDamageSources().drown(), 2.0f);
            } else {
                this.waterTicks = 0;
                if (this.flooded() && this.isOnGround() && this.age % 100 == 0) this.dataTracker.set(FLOODED, false);
            }
        } else {
            int stage = this.damageStage();
            if (stage >= 1 && this.age % (6 - stage) == 0) {
                this.getWorld().addParticle(stage >= 3 ? ParticleTypes.FLAME : ParticleTypes.LARGE_SMOKE,
                    this.getX(), this.getY() + 0.9, this.getZ(), 0, 0.05, 0);
            }
            if (this.flooded()) this.getWorld().addParticle(ParticleTypes.BUBBLE, this.getX(), this.getY() + 0.6, this.getZ(), 0, 0.05, 0);
        }
    }
    @Override public boolean damage(DamageSource source, float amount) {
        if (source.getAttacker() instanceof PlayerEntity && this.hasPassenger(source.getAttacker())) return false;
        boolean ok = super.damage(source, amount);
        if (ok && !this.getWorld().isClient && this.getHealth() <= 0) {
            this.dropStack(new ItemStack(MoonHyperDrive.CAR_ITEMS.get(this.carType())));
            if (this.getWorld() instanceof ServerWorld sw) sw.spawnParticles(ParticleTypes.EXPLOSION, this.getX(), this.getY() + 0.5, this.getZ(), 3, 0.4, 0.3, 0.4, 0.02);
        }
        return ok;
    }
    @Override public void writeCustomDataToNbt(NbtCompound nbt) {
        super.writeCustomDataToNbt(nbt);
        nbt.putString("CarType", this.carType().id);
        nbt.putInt("Paint", this.paint());
        nbt.putInt("Upgrade", this.upgrade());
        nbt.putBoolean("Flooded", this.flooded());
    }
    @Override public void readCustomDataFromNbt(NbtCompound nbt) {
        super.readCustomDataFromNbt(nbt);
        this.dataTracker.set(TYPE, nbt.getString("CarType"));
        this.dataTracker.set(PAINT, nbt.getInt("Paint"));
        this.dataTracker.set(UPGRADE, nbt.getInt("Upgrade"));
        this.dataTracker.set(FLOODED, nbt.getBoolean("Flooded"));
    }
}
