package com.jlj.kmp.wgpu

/**
 * ADR 0010：用 [CommandEncoder.copyTextureToTexture] 填 mip 链。
 *
 * **不是**滤波下采样：每一级把上一 mip 的左上角 `⌊w/2⌋×⌊h/2⌋` 区域 **1:1 blit**
 * 到下一 mip（WebGPU copy 不缩放）。适合功率-of-two、同格式、且纹理已带
 * `COPY_SRC | COPY_DST` 的兼容路径；真正的 generateMipmap（盒滤波 / 双线性）
 * 请走 Render/Compute pass。
 *
 * 要求：[texture.mipLevelCount] ≥ 2；宽高在每一级减半后 ≥ 1。
 */
fun CommandEncoder.generateMipmap(texture: Texture) {
    owner.ensureOwnerThread()
    if (!texture.isAlive) throw IllegalStateException("Texture destroyed")
    if (!owner.sameAs(texture.owner)) {
        throw IllegalArgumentException("Texture belongs to another owner")
    }
    if (texture.mipLevelCount < 2) {
        throw IllegalArgumentException("generateMipmap requires mipLevelCount >= 2")
    }
    var w = texture.width
    var h = texture.height
    for (level in 0 until texture.mipLevelCount - 1) {
        val nextW = (w / 2).coerceAtLeast(1)
        val nextH = (h / 2).coerceAtLeast(1)
        copyTextureToTexture(
            source = TexelCopyTextureInfo(texture, mipLevel = level),
            destination = TexelCopyTextureInfo(texture, mipLevel = level + 1),
            copySize = Extent3D(nextW, nextH, 1),
        )
        w = nextW
        h = nextH
    }
}
