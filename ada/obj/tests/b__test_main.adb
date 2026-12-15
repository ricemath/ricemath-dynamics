pragma Warnings (Off);
pragma Ada_95;
pragma Source_File_Name (ada_main, Spec_File_Name => "b__test_main.ads");
pragma Source_File_Name (ada_main, Body_File_Name => "b__test_main.adb");
pragma Suppress (Overflow_Check);
with Ada.Exceptions;

package body ada_main is

   E073 : Short_Integer; pragma Import (Ada, E073, "system__os_lib_E");
   E008 : Short_Integer; pragma Import (Ada, E008, "ada__exceptions_E");
   E013 : Short_Integer; pragma Import (Ada, E013, "system__soft_links_E");
   E024 : Short_Integer; pragma Import (Ada, E024, "system__exception_table_E");
   E040 : Short_Integer; pragma Import (Ada, E040, "ada__containers_E");
   E068 : Short_Integer; pragma Import (Ada, E068, "ada__io_exceptions_E");
   E031 : Short_Integer; pragma Import (Ada, E031, "ada__numerics_E");
   E055 : Short_Integer; pragma Import (Ada, E055, "ada__strings_E");
   E057 : Short_Integer; pragma Import (Ada, E057, "ada__strings__maps_E");
   E060 : Short_Integer; pragma Import (Ada, E060, "ada__strings__maps__constants_E");
   E045 : Short_Integer; pragma Import (Ada, E045, "interfaces__c_E");
   E025 : Short_Integer; pragma Import (Ada, E025, "system__exceptions_E");
   E084 : Short_Integer; pragma Import (Ada, E084, "system__object_reader_E");
   E050 : Short_Integer; pragma Import (Ada, E050, "system__dwarf_lines_E");
   E020 : Short_Integer; pragma Import (Ada, E020, "system__soft_links__initialize_E");
   E039 : Short_Integer; pragma Import (Ada, E039, "system__traceback__symbolic_E");
   E006 : Short_Integer; pragma Import (Ada, E006, "ada__assertions_E");
   E121 : Short_Integer; pragma Import (Ada, E121, "ada__strings__utf_encoding_E");
   E129 : Short_Integer; pragma Import (Ada, E129, "ada__tags_E");
   E119 : Short_Integer; pragma Import (Ada, E119, "ada__strings__text_buffers_E");
   E227 : Short_Integer; pragma Import (Ada, E227, "gnat_E");
   E117 : Short_Integer; pragma Import (Ada, E117, "ada__streams_E");
   E169 : Short_Integer; pragma Import (Ada, E169, "system__file_control_block_E");
   E139 : Short_Integer; pragma Import (Ada, E139, "system__finalization_root_E");
   E115 : Short_Integer; pragma Import (Ada, E115, "ada__finalization_E");
   E166 : Short_Integer; pragma Import (Ada, E166, "system__file_io_E");
   E173 : Short_Integer; pragma Import (Ada, E173, "system__storage_pools_E");
   E171 : Short_Integer; pragma Import (Ada, E171, "system__finalization_masters_E");
   E263 : Short_Integer; pragma Import (Ada, E263, "system__storage_pools__subpools_E");
   E151 : Short_Integer; pragma Import (Ada, E151, "ada__strings__unbounded_E");
   E107 : Short_Integer; pragma Import (Ada, E107, "ada__calendar_E");
   E189 : Short_Integer; pragma Import (Ada, E189, "ada__text_io_E");
   E224 : Short_Integer; pragma Import (Ada, E224, "system__pool_global_E");
   E175 : Short_Integer; pragma Import (Ada, E175, "system__regexp_E");
   E105 : Short_Integer; pragma Import (Ada, E105, "ada__directories_E");
   E193 : Short_Integer; pragma Import (Ada, E193, "aunit_E");
   E195 : Short_Integer; pragma Import (Ada, E195, "aunit__memory_E");
   E202 : Short_Integer; pragma Import (Ada, E202, "aunit__memory__utils_E");
   E199 : Short_Integer; pragma Import (Ada, E199, "ada_containers__aunit_lists_E");
   E222 : Short_Integer; pragma Import (Ada, E222, "aunit__tests_E");
   E206 : Short_Integer; pragma Import (Ada, E206, "aunit__time_measure_E");
   E204 : Short_Integer; pragma Import (Ada, E204, "aunit__test_results_E");
   E197 : Short_Integer; pragma Import (Ada, E197, "aunit__assertions_E");
   E233 : Short_Integer; pragma Import (Ada, E233, "aunit__test_filters_E");
   E235 : Short_Integer; pragma Import (Ada, E235, "aunit__simple_test_cases_E");
   E230 : Short_Integer; pragma Import (Ada, E230, "aunit__reporter_E");
   E240 : Short_Integer; pragma Import (Ada, E240, "aunit__reporter__text_E");
   E251 : Short_Integer; pragma Import (Ada, E251, "aunit__test_fixtures_E");
   E249 : Short_Integer; pragma Import (Ada, E249, "aunit__test_caller_E");
   E247 : Short_Integer; pragma Import (Ada, E247, "aunit__test_suites_E");
   E245 : Short_Integer; pragma Import (Ada, E245, "aunit__run_E");
   E255 : Short_Integer; pragma Import (Ada, E255, "fixture_reader_E");
   E269 : Short_Integer; pragma Import (Ada, E269, "fixture_replay_E");
   E273 : Short_Integer; pragma Import (Ada, E273, "ricemath_dynamics_counts_E");
   E271 : Short_Integer; pragma Import (Ada, E271, "ricemath_dynamics_E");
   E287 : Short_Integer; pragma Import (Ada, E287, "ricemath_dynamics__central_E");
   E299 : Short_Integer; pragma Import (Ada, E299, "ricemath_dynamics__damping_E");
   E289 : Short_Integer; pragma Import (Ada, E289, "ricemath_dynamics__free_E");
   E253 : Short_Integer; pragma Import (Ada, E253, "dynamics_tests_E");
   E301 : Short_Integer; pragma Import (Ada, E301, "ricemath_dynamics__harmonic_E");
   E303 : Short_Integer; pragma Import (Ada, E303, "ricemath_dynamics__modes_E");
   E297 : Short_Integer; pragma Import (Ada, E297, "modal_tests_E");
   E307 : Short_Integer; pragma Import (Ada, E307, "ricemath_dynamics__newmark_E");
   E311 : Short_Integer; pragma Import (Ada, E311, "newmark_tests_E");
   E309 : Short_Integer; pragma Import (Ada, E309, "ricemath_dynamics__newmark__mdof_support_E");
   E305 : Short_Integer; pragma Import (Ada, E305, "newmark_support_tests_E");
   E295 : Short_Integer; pragma Import (Ada, E295, "ricemath_dynamics__piecewise_E");
   E313 : Short_Integer; pragma Import (Ada, E313, "piecewise_tests_E");
   E293 : Short_Integer; pragma Import (Ada, E293, "ricemath_dynamics__modal_E");
   E291 : Short_Integer; pragma Import (Ada, E291, "modal_replay_tests_E");
   E317 : Short_Integer; pragma Import (Ada, E317, "ricemath_dynamics__pulse_E");
   E319 : Short_Integer; pragma Import (Ada, E319, "ricemath_dynamics__spectrum_E");
   E315 : Short_Integer; pragma Import (Ada, E315, "pulse_spectrum_tests_E");

   Sec_Default_Sized_Stacks : array (1 .. 1) of aliased System.Secondary_Stack.SS_Stack (System.Parameters.Runtime_Default_Sec_Stack_Size);

   Local_Priority_Specific_Dispatching : constant String := "";
   Local_Interrupt_States : constant String := "";

   Is_Elaborated : Boolean := False;

   procedure finalize_library is
   begin
      E255 := E255 - 1;
      declare
         procedure F1;
         pragma Import (Ada, F1, "fixture_reader__finalize_spec");
      begin
         F1;
      end;
      E247 := E247 - 1;
      declare
         procedure F2;
         pragma Import (Ada, F2, "aunit__test_suites__finalize_spec");
      begin
         F2;
      end;
      E251 := E251 - 1;
      declare
         procedure F3;
         pragma Import (Ada, F3, "aunit__test_fixtures__finalize_spec");
      begin
         F3;
      end;
      E240 := E240 - 1;
      declare
         procedure F4;
         pragma Import (Ada, F4, "aunit__reporter__text__finalize_spec");
      begin
         F4;
      end;
      E233 := E233 - 1;
      E235 := E235 - 1;
      declare
         procedure F5;
         pragma Import (Ada, F5, "aunit__simple_test_cases__finalize_spec");
      begin
         F5;
      end;
      declare
         procedure F6;
         pragma Import (Ada, F6, "aunit__test_filters__finalize_spec");
      begin
         F6;
      end;
      E197 := E197 - 1;
      declare
         procedure F7;
         pragma Import (Ada, F7, "aunit__assertions__finalize_spec");
      begin
         F7;
      end;
      E204 := E204 - 1;
      declare
         procedure F8;
         pragma Import (Ada, F8, "aunit__test_results__finalize_spec");
      begin
         F8;
      end;
      declare
         procedure F9;
         pragma Import (Ada, F9, "aunit__tests__finalize_spec");
      begin
         E222 := E222 - 1;
         F9;
      end;
      declare
         procedure F10;
         pragma Import (Ada, F10, "ada__directories__finalize_body");
      begin
         E105 := E105 - 1;
         F10;
      end;
      declare
         procedure F11;
         pragma Import (Ada, F11, "ada__directories__finalize_spec");
      begin
         F11;
      end;
      E175 := E175 - 1;
      declare
         procedure F12;
         pragma Import (Ada, F12, "system__regexp__finalize_spec");
      begin
         F12;
      end;
      E224 := E224 - 1;
      declare
         procedure F13;
         pragma Import (Ada, F13, "system__pool_global__finalize_spec");
      begin
         F13;
      end;
      E189 := E189 - 1;
      declare
         procedure F14;
         pragma Import (Ada, F14, "ada__text_io__finalize_spec");
      begin
         F14;
      end;
      E151 := E151 - 1;
      declare
         procedure F15;
         pragma Import (Ada, F15, "ada__strings__unbounded__finalize_spec");
      begin
         F15;
      end;
      E263 := E263 - 1;
      declare
         procedure F16;
         pragma Import (Ada, F16, "system__storage_pools__subpools__finalize_spec");
      begin
         F16;
      end;
      E171 := E171 - 1;
      declare
         procedure F17;
         pragma Import (Ada, F17, "system__finalization_masters__finalize_spec");
      begin
         F17;
      end;
      declare
         procedure F18;
         pragma Import (Ada, F18, "system__file_io__finalize_body");
      begin
         E166 := E166 - 1;
         F18;
      end;
      declare
         procedure Reraise_Library_Exception_If_Any;
            pragma Import (Ada, Reraise_Library_Exception_If_Any, "__gnat_reraise_library_exception_if_any");
      begin
         Reraise_Library_Exception_If_Any;
      end;
   end finalize_library;

   procedure adafinal is
      procedure s_stalib_adafinal;
      pragma Import (Ada, s_stalib_adafinal, "system__standard_library__adafinal");

      procedure Runtime_Finalize;
      pragma Import (C, Runtime_Finalize, "__gnat_runtime_finalize");

   begin
      if not Is_Elaborated then
         return;
      end if;
      Is_Elaborated := False;
      Runtime_Finalize;
      s_stalib_adafinal;
   end adafinal;

   type No_Param_Proc is access procedure;
   pragma Favor_Top_Level (No_Param_Proc);

   procedure adainit is
      Main_Priority : Integer;
      pragma Import (C, Main_Priority, "__gl_main_priority");
      Time_Slice_Value : Integer;
      pragma Import (C, Time_Slice_Value, "__gl_time_slice_val");
      WC_Encoding : Character;
      pragma Import (C, WC_Encoding, "__gl_wc_encoding");
      Locking_Policy : Character;
      pragma Import (C, Locking_Policy, "__gl_locking_policy");
      Queuing_Policy : Character;
      pragma Import (C, Queuing_Policy, "__gl_queuing_policy");
      Task_Dispatching_Policy : Character;
      pragma Import (C, Task_Dispatching_Policy, "__gl_task_dispatching_policy");
      Priority_Specific_Dispatching : System.Address;
      pragma Import (C, Priority_Specific_Dispatching, "__gl_priority_specific_dispatching");
      Num_Specific_Dispatching : Integer;
      pragma Import (C, Num_Specific_Dispatching, "__gl_num_specific_dispatching");
      Main_CPU : Integer;
      pragma Import (C, Main_CPU, "__gl_main_cpu");
      Interrupt_States : System.Address;
      pragma Import (C, Interrupt_States, "__gl_interrupt_states");
      Num_Interrupt_States : Integer;
      pragma Import (C, Num_Interrupt_States, "__gl_num_interrupt_states");
      Unreserve_All_Interrupts : Integer;
      pragma Import (C, Unreserve_All_Interrupts, "__gl_unreserve_all_interrupts");
      Detect_Blocking : Integer;
      pragma Import (C, Detect_Blocking, "__gl_detect_blocking");
      Default_Stack_Size : Integer;
      pragma Import (C, Default_Stack_Size, "__gl_default_stack_size");
      Default_Secondary_Stack_Size : System.Parameters.Size_Type;
      pragma Import (C, Default_Secondary_Stack_Size, "__gnat_default_ss_size");
      Bind_Env_Addr : System.Address;
      pragma Import (C, Bind_Env_Addr, "__gl_bind_env_addr");

      procedure Runtime_Initialize (Install_Handler : Integer);
      pragma Import (C, Runtime_Initialize, "__gnat_runtime_initialize");

      Finalize_Library_Objects : No_Param_Proc;
      pragma Import (C, Finalize_Library_Objects, "__gnat_finalize_library_objects");
      Binder_Sec_Stacks_Count : Natural;
      pragma Import (Ada, Binder_Sec_Stacks_Count, "__gnat_binder_ss_count");
      Default_Sized_SS_Pool : System.Address;
      pragma Import (Ada, Default_Sized_SS_Pool, "__gnat_default_ss_pool");

   begin
      if Is_Elaborated then
         return;
      end if;
      Is_Elaborated := True;
      Main_Priority := -1;
      Time_Slice_Value := -1;
      WC_Encoding := 'b';
      Locking_Policy := ' ';
      Queuing_Policy := ' ';
      Task_Dispatching_Policy := ' ';
      Priority_Specific_Dispatching :=
        Local_Priority_Specific_Dispatching'Address;
      Num_Specific_Dispatching := 0;
      Main_CPU := -1;
      Interrupt_States := Local_Interrupt_States'Address;
      Num_Interrupt_States := 0;
      Unreserve_All_Interrupts := 0;
      Detect_Blocking := 0;
      Default_Stack_Size := -1;

      ada_main'Elab_Body;
      Default_Secondary_Stack_Size := System.Parameters.Runtime_Default_Sec_Stack_Size;
      Binder_Sec_Stacks_Count := 1;
      Default_Sized_SS_Pool := Sec_Default_Sized_Stacks'Address;

      Runtime_Initialize (1);

      Finalize_Library_Objects := finalize_library'access;

      Ada.Exceptions'Elab_Spec;
      System.Soft_Links'Elab_Spec;
      System.Exception_Table'Elab_Body;
      E024 := E024 + 1;
      Ada.Containers'Elab_Spec;
      E040 := E040 + 1;
      Ada.Io_Exceptions'Elab_Spec;
      E068 := E068 + 1;
      Ada.Numerics'Elab_Spec;
      E031 := E031 + 1;
      Ada.Strings'Elab_Spec;
      E055 := E055 + 1;
      Ada.Strings.Maps'Elab_Spec;
      E057 := E057 + 1;
      Ada.Strings.Maps.Constants'Elab_Spec;
      E060 := E060 + 1;
      Interfaces.C'Elab_Spec;
      E045 := E045 + 1;
      System.Exceptions'Elab_Spec;
      E025 := E025 + 1;
      System.Object_Reader'Elab_Spec;
      E084 := E084 + 1;
      System.Dwarf_Lines'Elab_Spec;
      E050 := E050 + 1;
      System.Os_Lib'Elab_Body;
      E073 := E073 + 1;
      System.Soft_Links.Initialize'Elab_Body;
      E020 := E020 + 1;
      E013 := E013 + 1;
      System.Traceback.Symbolic'Elab_Body;
      E039 := E039 + 1;
      E008 := E008 + 1;
      Ada.Assertions'Elab_Spec;
      E006 := E006 + 1;
      Ada.Strings.Utf_Encoding'Elab_Spec;
      E121 := E121 + 1;
      Ada.Tags'Elab_Spec;
      Ada.Tags'Elab_Body;
      E129 := E129 + 1;
      Ada.Strings.Text_Buffers'Elab_Spec;
      E119 := E119 + 1;
      Gnat'Elab_Spec;
      E227 := E227 + 1;
      Ada.Streams'Elab_Spec;
      E117 := E117 + 1;
      System.File_Control_Block'Elab_Spec;
      E169 := E169 + 1;
      System.Finalization_Root'Elab_Spec;
      E139 := E139 + 1;
      Ada.Finalization'Elab_Spec;
      E115 := E115 + 1;
      System.File_Io'Elab_Body;
      E166 := E166 + 1;
      System.Storage_Pools'Elab_Spec;
      E173 := E173 + 1;
      System.Finalization_Masters'Elab_Spec;
      System.Finalization_Masters'Elab_Body;
      E171 := E171 + 1;
      System.Storage_Pools.Subpools'Elab_Spec;
      E263 := E263 + 1;
      Ada.Strings.Unbounded'Elab_Spec;
      E151 := E151 + 1;
      Ada.Calendar'Elab_Spec;
      Ada.Calendar'Elab_Body;
      E107 := E107 + 1;
      Ada.Text_Io'Elab_Spec;
      Ada.Text_Io'Elab_Body;
      E189 := E189 + 1;
      System.Pool_Global'Elab_Spec;
      E224 := E224 + 1;
      System.Regexp'Elab_Spec;
      E175 := E175 + 1;
      Ada.Directories'Elab_Spec;
      Ada.Directories'Elab_Body;
      E105 := E105 + 1;
      E195 := E195 + 1;
      E193 := E193 + 1;
      E202 := E202 + 1;
      E199 := E199 + 1;
      Aunit.Tests'Elab_Spec;
      E222 := E222 + 1;
      Aunit.Time_Measure'Elab_Spec;
      E206 := E206 + 1;
      Aunit.Test_Results'Elab_Spec;
      E204 := E204 + 1;
      Aunit.Assertions'Elab_Spec;
      Aunit.Assertions'Elab_Body;
      E197 := E197 + 1;
      Aunit.Test_Filters'Elab_Spec;
      Aunit.Simple_Test_Cases'Elab_Spec;
      E235 := E235 + 1;
      E233 := E233 + 1;
      Aunit.Reporter'Elab_Spec;
      E230 := E230 + 1;
      Aunit.Reporter.Text'Elab_Spec;
      E240 := E240 + 1;
      Aunit.Test_Fixtures'Elab_Spec;
      E251 := E251 + 1;
      E249 := E249 + 1;
      Aunit.Test_Suites'Elab_Spec;
      E247 := E247 + 1;
      E245 := E245 + 1;
      Fixture_Reader'Elab_Spec;
      E255 := E255 + 1;
      E269 := E269 + 1;
      E273 := E273 + 1;
      E271 := E271 + 1;
      E287 := E287 + 1;
      E299 := E299 + 1;
      E289 := E289 + 1;
      E253 := E253 + 1;
      E301 := E301 + 1;
      E303 := E303 + 1;
      E297 := E297 + 1;
      E307 := E307 + 1;
      E311 := E311 + 1;
      E309 := E309 + 1;
      E305 := E305 + 1;
      E295 := E295 + 1;
      E313 := E313 + 1;
      E293 := E293 + 1;
      E291 := E291 + 1;
      E317 := E317 + 1;
      E319 := E319 + 1;
      E315 := E315 + 1;
   end adainit;

   procedure Ada_Main_Program;
   pragma Import (Ada, Ada_Main_Program, "_ada_test_main");

   function main
     (argc : Integer;
      argv : System.Address;
      envp : System.Address)
      return Integer
   is
      procedure Initialize (Addr : System.Address);
      pragma Import (C, Initialize, "__gnat_initialize");

      procedure Finalize;
      pragma Import (C, Finalize, "__gnat_finalize");
      SEH : aliased array (1 .. 2) of Integer;

      Ensure_Reference : aliased System.Address := Ada_Main_Program_Name'Address;
      pragma Volatile (Ensure_Reference);

   begin
      if gnat_argc = 0 then
         gnat_argc := argc;
         gnat_argv := argv;
      end if;
      gnat_envp := envp;

      Initialize (SEH'Address);
      adainit;
      Ada_Main_Program;
      adafinal;
      Finalize;
      return (gnat_exit_status);
   end;

--  BEGIN Object file/option list
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/fixture_reader.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/fixture_replay.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/ricemath_dynamics_counts.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/ricemath_dynamics.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/ricemath_dynamics-central.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/ricemath_dynamics-damping.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/ricemath_dynamics-free.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/dynamics_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/ricemath_dynamics-harmonic.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/ricemath_dynamics-modes.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/modal_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/ricemath_dynamics-newmark.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/newmark_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/ricemath_dynamics-newmark-mdof_support.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/newmark_support_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/ricemath_dynamics-piecewise.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/piecewise_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/ricemath_dynamics-modal.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/modal_replay_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/ricemath_dynamics-pulse.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/ricemath_dynamics-spectrum.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/pulse_spectrum_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/test_main.o
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-131027-67be061599134f5cb20a050cba5c69ed/demand-969ff9a5226b4458b0d48dbd7bce2bb1-20261215-053428/work/ada/obj/tests/
   --   -L/usr/lib/x86_64-linux-gnu/ada/adalib/aunit/
   --   -L/usr/lib/gcc/x86_64-linux-gnu/14/adalib/
   --   -shared
   --   -lgnat-14
   --   -lm
   --   -ldl
--  END Object file/option list   

end ada_main;
