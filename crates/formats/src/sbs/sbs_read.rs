use add_material_core::Package;

#[derive(Debug)]
pub struct SbsRead {
    pub pkg: Package,
    pub warnings: Vec<String>,
}
