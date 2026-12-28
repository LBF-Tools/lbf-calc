fn main() {
    lbf_build::Resources {
        product: "LBF Calc",
        description: "LBF Calc — calculator with units, bases and calendar dates",
        icon: Some("res/app.ico"),
        manifest: true,
    }
    .compile();
}
