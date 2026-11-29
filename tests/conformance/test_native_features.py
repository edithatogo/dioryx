import struct
import unittest

from native_features import fat_chain, require_fragmented, parse_decmpfs


class NativeFeatureTests(unittest.TestCase):
    def test_fragmentation_requires_discontinuity_and_exact_length(self):
        links = {6: 8, 8: 12, 12: 0xffffffff}
        self.assertEqual(fat_chain(6, 20, 3, links.__getitem__), [6, 8, 12])
        self.assertEqual(require_fragmented([6, 8, 12], 3), [6, 8, 12])
        for chain, count in (([6, 7, 8], 3), ([6, 8], 3), ([6, 8, 6], 3)):
            with self.assertRaises(ValueError):
                require_fragmented(chain, count)

    def test_chain_rejects_free_cycle_out_of_bounds_and_wrong_length(self):
        for links in ({6: 0}, {6: 6}, {6: 22}, {6: 0xffffffff}, {6: 7, 7: 8, 8: 0xffffffff}):
            with self.assertRaises(ValueError):
                fat_chain(6, 20, 2, links.__getitem__)

    def test_compression_header_and_decoded_size_are_required(self):
        header = struct.pack('<IIQ', 0x636d7066, 3, 4096)
        self.assertEqual(parse_decmpfs(header + b'payload', 4096), 3)
        for raw, size in ((header[:15], 4096), (b'BAD!' + header[4:], 4096), (header, 4095)):
            with self.assertRaises(ValueError):
                parse_decmpfs(raw, size)
