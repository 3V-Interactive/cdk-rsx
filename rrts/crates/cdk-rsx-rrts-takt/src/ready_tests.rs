
    use super::*;

    #[test]
    fn singleton_successors_stay_inline_until_simultaneous_output_requires_spill() {
        let mut queue = ReadyQueue::new();
        for value in 0..100 {
            assert!(queue.is_empty());
            queue.push_back(value);
            assert!(matches!(queue, ReadyQueue::Inline(Some(_))));
            assert_eq!(queue.pop_front(), Some(value));
        }
        queue.push_back(100);
        queue.push_back(101);
        assert!(matches!(queue, ReadyQueue::Spilled(_)));
        assert_eq!(queue.pop_front(), Some(100));
        queue.push_back(102);
        assert_eq!(queue.pop_front(), Some(101));
        assert_eq!(queue.pop_front(), Some(102));
        assert!(queue.is_empty());
        assert_eq!(queue.pop_front(), None);
    }

    #[test]
    fn work_queue_frame_has_only_one_inline_item() {
        type Work = crate::state::Work;
        let original = std::mem::size_of::<VecDeque<Work>>();
        let inline = std::mem::size_of::<ReadyQueue<Work>>();
        assert!(inline <= original + std::mem::size_of::<Work>());
        println!(
            "Work={} VecDeque={} ReadyQueue={} extra_bytes={}",
            std::mem::size_of::<Work>(),
            original,
            inline,
            inline - original
        );
    }

    #[test]
    fn mixed_push_pop_and_flush_match_the_original_fifo() {
        let mut queue = ReadyQueue::new();
        let mut original = VecDeque::new();
        let mut actual = VecDeque::from([999]);
        let mut expected = actual.clone();
        for value in 0..200 {
            queue.push_back(value);
            original.push_back(value);
            if value % 3 == 0 {
                assert_eq!(queue.pop_front(), original.pop_front());
            }
            if value % 17 == 0 {
                while let Some(work) = queue.pop_front() {
                    actual.push_back(work);
                }
                expected.append(&mut original);
                assert_eq!(actual, expected);
                assert!(queue.is_empty());
            }
        }
        while let Some(work) = queue.pop_front() {
            actual.push_back(work);
        }
        expected.append(&mut original);
        assert_eq!(actual, expected);
    }
