// Handwritten Rust adapter signatures selected from each original source grammar document.
impl seed1::Bindings for operations::Operations {
    type OperationAdd2<'a> = operations::Transform<0, 2>;
    fn add2(&self) -> Self::OperationAdd2<'_> {
        operations::Transform::<0, 2>
    }
    type OperationAdd3<'a> = operations::Transform<0, 3>;
    fn add3(&self) -> Self::OperationAdd3<'_> {
        operations::Transform::<0, 3>
    }
    type OperationDecrement<'a> = operations::Transform<2, 0>;
    fn decrement(&self) -> Self::OperationDecrement<'_> {
        operations::Transform::<2, 0>
    }
    type OperationFinish<'a> = operations::Finish;
    fn finish(&self) -> Self::OperationFinish<'_> {
        operations::Finish
    }
    type OperationLoop1<'a> = operations::Transform<1, 1>;
    fn loop1(&self) -> Self::OperationLoop1<'_> {
        operations::Transform::<1, 1>
    }
    type OperationMark<'a> = operations::Transform<3, 0>;
    fn mark(&self) -> Self::OperationMark<'_> {
        operations::Transform::<3, 0>
    }
    fn initialize(&self, value: &memory::Input) -> memory::Stage {
        operations::initialize(value)
    }
    fn local4(
        &self,
        _: &flow::Context,
        value: &memory::Stage,
    ) -> flow::Known<memory::Stage, memory::Error> {
        self.counts.borrow_mut().local += 1;
        flow::Known::Ok(operations::add(value, 4))
    }
    fn read1(&self, value: &memory::Stage) -> memory::Stage {
        operations::add(value, 1)
    }
    fn read3(&self, value: &memory::Stage) -> memory::Stage {
        operations::add(value, 3)
    }
    fn remote(
        &self,
        _: flow::Context,
        value: memory::Stage,
    ) -> impl std::future::Future<Output = flow::Reply<memory::Stage, memory::Error>> + 'static
    {
        self.counts.borrow_mut().attempts += 1;
        let success = self.success;
        async move {
            if success {
                flow::Reply::Resolved(flow::Known::Ok(operations::add(&value, 42)))
            } else {
                flow::Reply::Resolved(flow::Known::Err(memory::Error::Temporary))
            }
        }
    }
}
impl seed2::Bindings for operations::Operations {
    type OperationAdd2<'a> = operations::Transform<0, 2>;
    fn add2(&self) -> Self::OperationAdd2<'_> {
        operations::Transform::<0, 2>
    }
    type OperationAdd5<'a> = operations::Transform<0, 5>;
    fn add5(&self) -> Self::OperationAdd5<'_> {
        operations::Transform::<0, 5>
    }
    type OperationDecrement<'a> = operations::Transform<2, 0>;
    fn decrement(&self) -> Self::OperationDecrement<'_> {
        operations::Transform::<2, 0>
    }
    type OperationFinish<'a> = operations::Finish;
    fn finish(&self) -> Self::OperationFinish<'_> {
        operations::Finish
    }
    type OperationLoop1<'a> = operations::Transform<1, 1>;
    fn loop1(&self) -> Self::OperationLoop1<'_> {
        operations::Transform::<1, 1>
    }
    type OperationMark<'a> = operations::Transform<3, 0>;
    fn mark(&self) -> Self::OperationMark<'_> {
        operations::Transform::<3, 0>
    }
    fn initialize(&self, value: &memory::Input) -> memory::Stage {
        operations::initialize(value)
    }
    fn local1(
        &self,
        _: &flow::Context,
        value: &memory::Stage,
    ) -> flow::Known<memory::Stage, memory::Error> {
        self.counts.borrow_mut().local += 1;
        flow::Known::Ok(operations::add(value, 1))
    }
    fn local4(
        &self,
        _: &flow::Context,
        value: &memory::Stage,
    ) -> flow::Known<memory::Stage, memory::Error> {
        self.counts.borrow_mut().local += 1;
        flow::Known::Ok(operations::add(value, 4))
    }
    fn read2(&self, value: &memory::Stage) -> memory::Stage {
        operations::add(value, 2)
    }
    fn remote(
        &self,
        _: flow::Context,
        value: memory::Stage,
    ) -> impl std::future::Future<Output = flow::Reply<memory::Stage, memory::Error>> + 'static
    {
        self.counts.borrow_mut().attempts += 1;
        let success = self.success;
        async move {
            if success {
                flow::Reply::Resolved(flow::Known::Ok(operations::add(&value, 42)))
            } else {
                flow::Reply::Resolved(flow::Known::Err(memory::Error::Temporary))
            }
        }
    }
}
impl seed3::Bindings for operations::Operations {
    type OperationAdd1<'a> = operations::Transform<0, 1>;
    fn add1(&self) -> Self::OperationAdd1<'_> {
        operations::Transform::<0, 1>
    }
    type OperationAdd3<'a> = operations::Transform<0, 3>;
    fn add3(&self) -> Self::OperationAdd3<'_> {
        operations::Transform::<0, 3>
    }
    type OperationAdd4<'a> = operations::Transform<0, 4>;
    fn add4(&self) -> Self::OperationAdd4<'_> {
        operations::Transform::<0, 4>
    }
    type OperationAdd5<'a> = operations::Transform<0, 5>;
    fn add5(&self) -> Self::OperationAdd5<'_> {
        operations::Transform::<0, 5>
    }
    type OperationDecrement<'a> = operations::Transform<2, 0>;
    fn decrement(&self) -> Self::OperationDecrement<'_> {
        operations::Transform::<2, 0>
    }
    type OperationFinish<'a> = operations::Finish;
    fn finish(&self) -> Self::OperationFinish<'_> {
        operations::Finish
    }
    type OperationLoop0<'a> = operations::Transform<1, 0>;
    fn loop0(&self) -> Self::OperationLoop0<'_> {
        operations::Transform::<1, 0>
    }
    type OperationLoop3<'a> = operations::Transform<1, 3>;
    fn loop3(&self) -> Self::OperationLoop3<'_> {
        operations::Transform::<1, 3>
    }
    type OperationMark<'a> = operations::Transform<3, 0>;
    fn mark(&self) -> Self::OperationMark<'_> {
        operations::Transform::<3, 0>
    }
    fn initialize(&self, value: &memory::Input) -> memory::Stage {
        operations::initialize(value)
    }
    fn local4(
        &self,
        _: &flow::Context,
        value: &memory::Stage,
    ) -> flow::Known<memory::Stage, memory::Error> {
        self.counts.borrow_mut().local += 1;
        flow::Known::Ok(operations::add(value, 4))
    }
    fn local5(
        &self,
        _: &flow::Context,
        value: &memory::Stage,
    ) -> flow::Known<memory::Stage, memory::Error> {
        self.counts.borrow_mut().local += 1;
        flow::Known::Ok(operations::add(value, 5))
    }
    fn read1(&self, value: &memory::Stage) -> memory::Stage {
        operations::add(value, 1)
    }
    fn read3(&self, value: &memory::Stage) -> memory::Stage {
        operations::add(value, 3)
    }
    fn read4(&self, value: &memory::Stage) -> memory::Stage {
        operations::add(value, 4)
    }
    fn remote(
        &self,
        _: flow::Context,
        value: memory::Stage,
    ) -> impl std::future::Future<Output = flow::Reply<memory::Stage, memory::Error>> + 'static
    {
        self.counts.borrow_mut().attempts += 1;
        let success = self.success;
        async move {
            if success {
                flow::Reply::Resolved(flow::Known::Ok(operations::add(&value, 42)))
            } else {
                flow::Reply::Resolved(flow::Known::Err(memory::Error::Temporary))
            }
        }
    }
}
impl seed4::Bindings for operations::Operations {
    type OperationAdd1<'a> = operations::Transform<0, 1>;
    fn add1(&self) -> Self::OperationAdd1<'_> {
        operations::Transform::<0, 1>
    }
    type OperationAdd2<'a> = operations::Transform<0, 2>;
    fn add2(&self) -> Self::OperationAdd2<'_> {
        operations::Transform::<0, 2>
    }
    type OperationAdd3<'a> = operations::Transform<0, 3>;
    fn add3(&self) -> Self::OperationAdd3<'_> {
        operations::Transform::<0, 3>
    }
    type OperationAdd4<'a> = operations::Transform<0, 4>;
    fn add4(&self) -> Self::OperationAdd4<'_> {
        operations::Transform::<0, 4>
    }
    type OperationAdd5<'a> = operations::Transform<0, 5>;
    fn add5(&self) -> Self::OperationAdd5<'_> {
        operations::Transform::<0, 5>
    }
    type OperationDecrement<'a> = operations::Transform<2, 0>;
    fn decrement(&self) -> Self::OperationDecrement<'_> {
        operations::Transform::<2, 0>
    }
    type OperationFinish<'a> = operations::Finish;
    fn finish(&self) -> Self::OperationFinish<'_> {
        operations::Finish
    }
    type OperationLoop1<'a> = operations::Transform<1, 1>;
    fn loop1(&self) -> Self::OperationLoop1<'_> {
        operations::Transform::<1, 1>
    }
    type OperationLoop2<'a> = operations::Transform<1, 2>;
    fn loop2(&self) -> Self::OperationLoop2<'_> {
        operations::Transform::<1, 2>
    }
    type OperationMark<'a> = operations::Transform<3, 0>;
    fn mark(&self) -> Self::OperationMark<'_> {
        operations::Transform::<3, 0>
    }
    fn initialize(&self, value: &memory::Input) -> memory::Stage {
        operations::initialize(value)
    }
    fn local3(
        &self,
        _: &flow::Context,
        value: &memory::Stage,
    ) -> flow::Known<memory::Stage, memory::Error> {
        self.counts.borrow_mut().local += 1;
        flow::Known::Ok(operations::add(value, 3))
    }
    fn local5(
        &self,
        _: &flow::Context,
        value: &memory::Stage,
    ) -> flow::Known<memory::Stage, memory::Error> {
        self.counts.borrow_mut().local += 1;
        flow::Known::Ok(operations::add(value, 5))
    }
    fn read2(&self, value: &memory::Stage) -> memory::Stage {
        operations::add(value, 2)
    }
    fn remote(
        &self,
        _: flow::Context,
        value: memory::Stage,
    ) -> impl std::future::Future<Output = flow::Reply<memory::Stage, memory::Error>> + 'static
    {
        self.counts.borrow_mut().attempts += 1;
        let success = self.success;
        async move {
            if success {
                flow::Reply::Resolved(flow::Known::Ok(operations::add(&value, 42)))
            } else {
                flow::Reply::Resolved(flow::Known::Err(memory::Error::Temporary))
            }
        }
    }
}
